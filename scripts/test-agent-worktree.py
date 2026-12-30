#!/usr/bin/env python3
"""Exercise the helper in disposable repositories, without touching Bella's Git state."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


class WorktreeHelperTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="bella-worktree-test-")
        self.addCleanup(self.temp.cleanup)
        self.repo = Path(self.temp.name)
        # Exclude inherited repository/config overrides from disposable Git commands.
        self.env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        self.env.update(GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL="/dev/null")
        self.git("init", "-q")
        self.git("config", "user.name", "Helper test")
        self.git("config", "user.email", "helper@example.invalid")
        self.git("config", "core.hooksPath", "/dev/null")
        paths = [
            "AGENTS.md", "docs/architecture.md", "docs/features/core-engine/EXECUTION.md",
            "docs/features/core-engine/TASKS/CE-007-test.md", "scripts/verify.sh",
            "Cargo.toml", "Cargo.lock", "src/main.rs", "src/tests.rs",
            "src/loader/texture.rs", "assets/reference/scene.obj",
            "assets/reference/orientation.png",
        ]
        for name in paths:
            path = self.repo / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("fixture\n")
        (self.repo / ".gitignore").write_text("/.worktrees/\n")
        shutil.copyfile(Path(__file__).with_name("agent-worktree.sh"),
                        self.repo / "scripts/agent-worktree.sh")
        self.git("add", ".")  # Synthetic fixture only; never the real repository.
        self.git("-c", "commit.gpgsign=false", "commit", "-qm", "Fixture baseline")

    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.repo, env=self.env,
                              text=True, capture_output=True, check=True).stdout.strip()

    def helper(self, *args, worker=False):
        directory = self.repo / ".worktrees/CE-007" if worker else self.repo
        return subprocess.run(["bash", "scripts/agent-worktree.sh", *args],
                              cwd=directory, env=self.env, text=True, capture_output=True)

    def test_isolation_and_existing_destination(self):
        base = self.git("rev-parse", "HEAD")
        result = self.helper("CE-007")
        self.assertEqual(result.returncode, 0, result.stderr)
        worker = self.repo / ".worktrees/CE-007"
        self.assertIn(base, result.stdout)
        self.assertEqual(self.git("rev-parse", "agent/CE-007"), base)
        (worker / "src/main.rs").write_text("worker edit\n")
        self.assertEqual((self.repo / "src/main.rs").read_text(), "fixture\n")
        self.assertEqual(self.git("status", "--porcelain"), "")
        self.assertNotEqual(self.helper("CE-007").returncode, 0)
        self.assertIn("primary checkout", self.helper("CE-007", worker=True).stderr)

    def test_dirty_baselines(self):
        for name in ("src/main.rs", "untracked.txt"):
            path = self.repo / name
            original = path.read_bytes() if path.exists() else None
            path.write_text("keep this work\n")
            result = self.helper("CE-007")
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("Baseline is dirty", result.stderr)
            self.assertEqual(path.read_text(), "keep this work\n")
            if original is None:
                path.unlink()
            else:
                path.write_bytes(original)
        self.assertFalse((self.repo / ".worktrees").exists())

    def test_missing_committed_asset(self):
        self.git("rm", "-q", "assets/reference/orientation.png")
        self.git("-c", "commit.gpgsign=false", "commit", "-qm", "Incomplete fixture")
        result = self.helper("CE-007")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("missing committed file", result.stderr)

    def test_invalid_unknown_and_existing_branch(self):
        for args in ((), ("../escape",), ("CE-999",), ("CE-007", "extra")):
            self.assertNotEqual(self.helper(*args).returncode, 0)
        self.git("branch", "agent/CE-007")
        result = self.helper("CE-007")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Branch already exists", result.stderr)


if __name__ == "__main__":
    unittest.main()
