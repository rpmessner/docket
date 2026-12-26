#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

# Gates from different checkouts share the machine through a few slots (scripts/gate_slot.py).
if [ -z "${DOCKET_GATE_SLOT:-}" ]; then
	exec python3 scripts/gate_slot.py -- bash scripts/gate.sh "$@"
fi

step() {
	local name=$1 start=$SECONDS status=0
	shift
	"$@" || status=$?
	echo "gate: $name $((SECONDS - start))s" >&2
	return "$status"
}

step fmt command /usr/sbin/mise exec -- cargo fmt --all --check
step clippy env CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo clippy --workspace --all-targets --all-features --locked
step no-desktop env CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo build --locked -p docket-cli --no-default-features
step test env INSTA_UPDATE=no /usr/sbin/mise exec -- cargo test --workspace --locked
step deny command /usr/sbin/mise exec -- cargo deny --locked check
step lint-floor python3 scripts/lint_floor.py guard/lints.floor.toml Cargo.toml
step guard-text scripts/guard-text.sh
step script-tests python3 -m unittest discover -s scripts -p 'test_*.py'
step mac-tests python3 -B -m unittest discover -s scripts/mac
