#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
# The platform boundary test is pinned: change it and this digest together, under review
# (Ryan, question docket-q-14bc26e99fd8c69d).
printf '%s\n' '3a9b33241d27a8bd2d86ef22cda5036fb2e2c769b309a217fbcf8777acc8354a  crates/docket-platform/tests/boundary.rs' | sha256sum --check -
command /usr/sbin/mise exec -- cargo test --locked -p docket-platform --test boundary
exec python3 scripts/guard_text.py
