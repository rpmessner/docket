#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
command /usr/sbin/mise exec -- cargo fmt --all --check
CARGO_BUILD_WARNINGS=deny command /usr/sbin/mise exec -- cargo clippy --workspace --all-targets --all-features --locked
INSTA_UPDATE=no command /usr/sbin/mise exec -- cargo test --workspace --locked
command /usr/sbin/mise exec -- cargo deny --locked check
python3 scripts/lint_floor.py guard/lints.floor.toml Cargo.toml
scripts/guard-text.sh
python3 -m unittest discover -s scripts -p 'test_*.py'
python3 -B -m unittest discover -s scripts/mac
