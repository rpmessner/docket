#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."

export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-3}
export RUST_TEST_THREADS=${RUST_TEST_THREADS:-3}
export INSTA_UPDATE=no
export DOCKET_CAPACITY_EXHAUSTIVE=1
status=0
# Every order of steps in each small machine, through the real slot read.
nice -n 19 /usr/sbin/mise exec -- cargo test --offline --locked \
	-p docket-core --lib slots::reading::capacity_model || status=$?
# The real binary: one read is one hold of the machine lock.
nice -n 19 /usr/sbin/mise exec -- cargo test --offline --locked \
	-p docket-cli --no-default-features --test slot_lock || status=$?
# Saved Ready → Backlog → Ready between reads invalidates the original grant.
nice -n 19 /usr/sbin/mise exec -- cargo test --offline --locked \
	-p docket-cli --no-default-features --test slots reschedul || status=$?
exit "$status"
