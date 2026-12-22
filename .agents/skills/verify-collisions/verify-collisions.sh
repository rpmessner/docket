#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."

export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-3}
export RUST_TEST_THREADS=${RUST_TEST_THREADS:-8}
export INSTA_UPDATE=no
export DOCKET_COLLISION_EXHAUSTIVE=1
# Every order of steps in each small machine, through the real slot read with
# collision enforcement on. Release mode: the widest bound is ~3 minutes there.
exec nice -n 19 /usr/sbin/mise exec -- cargo test --release --offline --locked \
	-p docket-core --lib slots::reading::collision_model
