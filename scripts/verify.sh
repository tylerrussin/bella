#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

# Only new test code is format-gated; legacy source needs a separate formatting pass.
rustfmt --edition 2024 --check src/tests.rs src/relative_motion.rs
cargo test --locked --all-targets
# Existing projection uses 3.14159. Keep behavior and report this lint as a warning.
# Other Clippy errors still fail; warnings remain visible, not a zero-warning gate.
cargo clippy --locked --all-targets -- -W clippy::approx_constant
cargo check --locked --all-targets
cargo build --locked
