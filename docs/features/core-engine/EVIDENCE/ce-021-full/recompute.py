#!/usr/bin/env python3
"""Audit the frozen CE-021 Git evidence from any Bella checkout with its objects."""
import ast
from collections import Counter
import csv
from datetime import datetime
from fractions import Fraction
import hashlib
import json
import math
from pathlib import Path
import subprocess
import sys

EVIDENCE = "bbb327bc295acb2523df31744a1d8b9a1de87385"
SOURCE = "0650b2f99a6831d660a08474ed420f0528be2c3a"
ROOT = "docs/features/core-engine/EVIDENCE/ce-021-full"
WINDOW = 60_000_000_000
BUDGET = 16_670_000
MEAN_LIMIT = 16_840_000
P95_LIMIT = 17_170_000
SERIES = {"interval": "interval_ns", "update_sum": "update_ns",
          "render": "render_ns", "present_call": "present_call_ns"}
EXPECTED = {
    "mode": "protocol-replay", "route": "reference-v1",
    "route_artifact": "src/replay.rs", "route_period_ns": "20000000000",
    "route_eye_y": "1.7", "route_interpolation": "linear; seconds and [X, Z, yaw, pitch]",
    "warmup_seconds": "10", "capture_seconds": "60",
    "compile_profile": "release", "compile_opt_level": "3", "compile_debug": "false",
    "compile_target": "x86_64-unknown-linux-gnu", "compile_rustflags_escaped": "",
    "checkout_git_head": SOURCE, "checkout_git_status_porcelain": "",
    "WGPU_BACKEND": "unset", "WGPU_ADAPTER_NAME": "unset", "WGPU_POWER_PREF": "unset",
    "WINIT_UNIX_BACKEND": "unset", "winit_backend": "Wayland", "wgpu_backend": "Vulkan",
    "adapter_vendor_id": "0x8086", "adapter_device_id": "0x46a8",
    "adapter_device_type": "IntegratedGpu", "session_xdg_session_type": "wayland",
    "physical_width": "800", "physical_height": "600", "window_scale_factor": "1",
    "internal_width": "800", "internal_height": "600", "capture_mode": "Locked",
    "monitor_scale_factor": "1", "presentation_requested_mode": "AutoVsync",
    "presentation_effective_mode": "unknown", "vertical_fov_deg": "90", "near": "0.1",
    "far": "1000", "mesh_x_bounds": "-6,6", "mesh_y_bounds": "0,5",
    "mesh_z_bounds": "3,14", "submitted_triangles": "16", "texture_width": "32",
    "texture_height": "32", "decoded_rgba8_bytes": "4096",
    "asset_verification": "decoded from SHA-256 verified byte snapshots",
}
KEYS = [(0.0, [0.0, 0.0, 0.0, 0.0]), (5.0, [0.0, 5.0, 0.0, -0.35]),
        (10.0, [3.0, 5.0, 0.65, -0.2]), (15.0, [-3.0, 5.0, -0.65, -0.2]),
        (20.0, [0.0, 0.0, 0.0, 0.0])]
IDENTITY = [[float(row == column) for column in range(4)] for row in range(4)]


def git(*args):
    return subprocess.check_output(["git", *args])


def blob(revision, path):
    return git("show", f"{revision}:{path}")


def artifact(path):
    return blob(EVIDENCE, f"{ROOT}/{path}").decode()


def digest(data):
    return hashlib.sha256(data).hexdigest()


def fields(text):
    return dict(line.split("=", 1) for line in text.splitlines())


def summarize(values):
    ordered = sorted(values)
    n = len(ordered)
    quantile = lambda percentage: ordered[math.ceil(Fraction(percentage * n, 100)) - 1]
    above = sum(value > BUDGET for value in ordered)
    return dict(count=n, mean_ns=Fraction(sum(ordered), n), median_ns=quantile(50),
                p95_ns=quantile(95), p99_ns=quantile(99), max_ns=ordered[-1],
                count_above_16670000_ns=above, fraction_above_16670000_ns=Fraction(above, n))


def approx(expected, recorded):
    return math.isclose(float(expected), float(recorded), rel_tol=1e-15, abs_tol=0)


def inspect_run(entry, previous_end):
    i = entry["number"]
    folder = f"run-{i}/"
    meta = {key: json.loads(value) for key, value in fields(artifact(folder + "metadata.txt")).items()}
    assert all(meta.get(key) == value for key, value in EXPECTED.items())
    assert ast.literal_eval(meta["route_keys"]) == KEYS
    assert ast.literal_eval(meta["world_matrix_row_major"]) == IDENTITY
    diagnostics = artifact(folder + "process.log")
    attempt = artifact(folder + "attempt.txt")
    assert diagnostics.splitlines() == [f"Timing capture saved in {entry['capture']}"]
    assert attempt == entry["attempt"] and entry["exit_code"] == 0
    assert attempt.splitlines()[:3] == ["status=started", "mode=protocol-replay", "status=complete"]
    started, ended = (datetime.fromisoformat(entry[field]) for field in ("started_utc", "ended_utc"))
    assert (previous_end is None or started >= previous_end) and (ended - started).total_seconds() >= 70
    rows = [{key: int(value) for key, value in row.items()}
            for row in csv.DictReader(artifact(folder + "frames.csv").splitlines())]
    report = {row["series"]: row for row in csv.DictReader(artifact(folder + "summary.csv").splitlines())}
    counts = Counter()
    total = 0
    remainders = []
    for index, row in enumerate(rows):
        assert row["start_ns"] == total < WINDOW, (i, index)
        assert row["interval_ns"] > 0, (i, index)
        assert row["update_count"] == 1 and row["submitted_triangles"] == 16, (i, index)
        stage = [row["update_ns"], row["render_ns"], row["present_call_ns"]]
        remaining = row["interval_ns"] - sum(stage)
        assert min(stage) > 0 and remaining >= 0, (i, index, remaining)
        remainders.append(remaining)
        counts[row["post_clip_triangles"]] += 1
        total += row["interval_ns"]
    recorded = fields(attempt)
    assert len(rows) == int(recorded["rows"])
    assert total == int(recorded["captured_interval_ns"]) >= WINDOW
    cadence = Fraction(len(rows) * 10**9, total)
    assert approx(cadence, recorded["cadence_hz"])
    metrics = {}
    assert set(report) == set(SERIES)
    for name, column in SERIES.items():
        metrics[name] = summarize([row[column] for row in rows])
        for statistic, value in metrics[name].items():
            record = report[name][statistic]
            matches = approx(value, record) if isinstance(value, Fraction) else value == int(record)
            assert matches, (i, name, statistic, value, record)
    return (meta, ended, len(rows), total, cadence, counts, min(remainders), metrics)


def main():
    assert git("rev-parse", EVIDENCE + "^").decode().strip() == SOURCE
    operator = json.loads(artifact("operator.json"))
    assert operator["source_revision"] == SOURCE and operator["source_status"] == ""
    assert operator["video_recorded"] is False and operator["power_profile"] == "balanced"
    assert operator["power_supply_online"]["/sys/class/power_supply/AC/online"] == "1"
    assert [entry["number"] for entry in operator["runs"]] == [1, 2, 3]
    assert len({entry["pid"] for entry in operator["runs"]}) == 3
    previous_end = None
    results = []
    for entry in operator["runs"]:
        result = inspect_run(entry, previous_end)
        previous_end = result[1]
        results.append(result)
    meta = results[0][0]
    assert all({key: value for key, value in run[0].items() if key != "monitor_native_id"}
               == {key: value for key, value in meta.items() if key != "monitor_native_id"}
               for run in results)
    assert meta["executable_sha256"] == operator["executable_sha256"]
    if len(sys.argv) == 2:
        assert digest(Path(sys.argv[1]).read_bytes()) == meta["executable_sha256"]
        print("Local executable digest matched.")
    for field, path in [("checkout_cargo_lock_sha256", "Cargo.lock"),
                        ("mesh_sha256", meta["mesh_path"].removeprefix("./")),
                        ("texture_sha256", meta["texture_path"].removeprefix("./"))]:
        assert digest(blob(SOURCE, path)) == meta[field], field
    paths = [b"Cargo.toml", b"Cargo.lock", b"build.rs"]
    paths += git("ls-tree", "-rz", "--name-only", SOURCE, "src").rstrip(b"\0").split(b"\0")
    manifest = b"".join(digest(blob(SOURCE, path.decode())).encode() + b"  " + path + b"\n"
                        for path in sorted(paths))
    assert digest(manifest) == meta["compile_inputs_sha256"]

    print("All four summary series matched in every run.")
    print("Shared observed monitor:", meta["monitor_name"], meta["monitor_size"],
          meta["monitor_refresh_millihertz"], "mHz")
    print("run | rows | total_ns | overshoot_ns | cadence_hz | mean_limit_met | p95_limit_met")
    for i, (_, _, n, total, cadence, counts, remainder, metrics) in enumerate(results, 1):
        interval = metrics["interval"]
        print(i, n, total, total - WINDOW, float(cadence),
              interval["mean_ns"] <= MEAN_LIMIT, interval["p95_ns"] <= P95_LIMIT, sep=" | ")
        print("Post-clip counts:", dict(sorted(counts.items())), "| min unmeasured interval ns:", remainder)
        for series, values in metrics.items():
            print(series, *(float(value) if isinstance(value, Fraction) else value
                            for value in values.values()))
    print("Across-run min/max in column order count, mean, median, p95, p99, max, exceedance count, fraction")
    for series in SERIES:
        observations = [run[-1][series] for run in results]
        print(series, *[(float(min(values)), float(max(values)))
                        if isinstance(values[0], Fraction) else (min(values), max(values))
                        for values in zip(*(obs.values() for obs in observations))])


if __name__ == "__main__":
    main()
