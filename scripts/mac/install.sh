#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
if [ "$(uname -s)" != Darwin ]; then
    echo 'Docket.app requires macOS' >&2
    exit 1
fi
exec cargo run --locked -p docket-cli --no-default-features -- install "$@"
