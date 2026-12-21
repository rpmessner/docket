#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."

if [[ $(uname -s) == Linux ]]; then
	if ! command -v bwrap >/dev/null; then
		printf '%s\n' 'verify-carry: Bubblewrap is required for the system-attributes regression' >&2
		exit 2
	fi
else
	printf '%s\n' 'verify-carry: the system-attributes regression is Linux-only' >&2
fi
unset DOCKET_TEST_CARRY_SYSTEM_ATTRIBUTES

export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-3}
export RUST_TEST_THREADS=${RUST_TEST_THREADS:-3}
export INSTA_UPDATE=no
nice -n 19 /usr/sbin/mise exec -- cargo test --offline --locked --no-fail-fast \
	-p docket-core --test carry_model --test carry
nice -n 19 /usr/sbin/mise exec -- cargo test --offline --locked \
	-p docket-cli --no-default-features --test receipt
