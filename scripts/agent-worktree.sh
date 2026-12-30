#!/usr/bin/env bash
# Create an isolated checkout from the primary repository's clean, committed HEAD.
set -euo pipefail

fail() { printf '%s\n' "$*" >&2; exit 1; }

[[ $# -eq 1 && $1 =~ ^CE-[0-9]{3}$ ]] || fail 'Usage: bash scripts/agent-worktree.sh CE-NNN'
task=$1
cd "$(dirname "${BASH_SOURCE[0]}")/.."
repo=$(git rev-parse --show-toplevel)
cd "$repo"
[[ -d .git ]] || fail 'Run the helper from the primary checkout, not a worker worktree.'
[[ -z $(git status --porcelain --untracked-files=all) ]] || fail \
  'Baseline is dirty. Review and commit the intended source, guidance, tests and reference assets first; never stage the whole tree automatically.'

base=$(git rev-parse --verify HEAD)
task_files=(docs/features/core-engine/TASKS/"$task"-*.md)
[[ ${#task_files[@]} -eq 1 && -f ${task_files[0]} ]] || fail "Expected one task record for $task."
for path in AGENTS.md docs/architecture.md docs/features/core-engine/EXECUTION.md \
  "${task_files[0]}" scripts/verify.sh Cargo.toml Cargo.lock src/main.rs \
  src/tests.rs src/loader/texture.rs assets/reference/scene.obj assets/reference/orientation.png; do
  git cat-file -e "$base:$path" 2>/dev/null || fail "Baseline is missing committed file: $path"
done

branch="agent/$task"
destination="$repo/.worktrees/$task"
[[ ! -e $destination ]] || fail "Destination already exists: $destination"
if git show-ref --verify --quiet "refs/heads/$branch"; then
  fail "Branch already exists: $branch (inspect it; the helper never resets or reuses branches)."
fi
mkdir -p "$repo/.worktrees"
git worktree add -b "$branch" "$destination" "$base"
printf 'Task: %s\nBase: %s\nBranch: %s\nWorktree: %s\n' "$task" "$base" "$branch" "$destination"
printf '%s\n' 'Check task prerequisites and record ownership in EXECUTION.md before dispatch.'
printf 'Verify in the worker: cd "%s" && bash scripts/verify.sh\n' "$destination"
