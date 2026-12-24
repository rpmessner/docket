#!/usr/bin/env bash
# Run in an isolated checkout on work_mac. See docs/specs/macos.md, M16.
set -u
if [[ $# -gt 1 || ( $# -eq 1 && $1 != --full ) ]]; then
    echo "Usage: $0 [--full]" >&2
    exit 2
fi
cd "$(dirname "$0")/../.." || exit 1
export CARGO_BUILD_WARNINGS=deny
if [[ $(uname -s) == Darwin ]]; then
    # Test inherits dev. Shrink __eh_frame for ld64's 24-bit unwind offsets.
    export CARGO_PROFILE_DEV_OPT_LEVEL=1
fi

check_tools() {
    rustup update stable --no-self-update || return
    rustup default stable || return
    rustc -Vv || return
    xcodebuild -version || return
    xcrun --sdk macosx --show-sdk-path || return
    if ! xcrun --sdk macosx metal --version; then
        xcodebuild -downloadComponent MetalToolchain || return
    fi
    xcrun --sdk macosx metal --version || return
    xcrun --sdk macosx --find metallib
}

build_window() {
    cargo build --locked -p docket-cli &&
        target/debug/docket show docket-lqi
}

build_cli() {
    cargo build --locked -p docket-cli --no-default-features --target-dir target/cli &&
        target/cli/debug/docket show docket-lqi
}

check_updater() {
    python3 -B -m unittest discover -s scripts -p test_enrollment.py &&
        DOCKET_TEST_CLI="$PWD/target/cli/debug/docket" python3 -B scripts/updater_checks.py \
            ScheduleRollout.test_enrolled_launch_agent_checks_in_under_default_path \
            ScheduleRollout.test_launch_agent_reaches_cargo_under_default_path \
            ScheduleRollout.test_failed_scheduled_build_logs_the_command_and_safe_diagnostics \
            ScheduleRollout.test_legacy_mac_enrollment_without_cargo_explains_how_to_recover \
            ScheduleRollout.test_scheduled_poll_explains_missing_enrollment_prerequisites \
            ScheduleRollout.test_unverified_sha_not_in_published_integration_history_rejected \
            Rollout.test_mac_refuses_ancestor_even_when_installed_cli_was_reviewed \
            Rollout.test_mac_accepts_a_descendant_of_the_reviewed_install \
            Rollout.test_mac_refuses_when_installed_history_is_unavailable \
            Rollout.test_mac_reports_a_hand_install_once_without_running_or_replacing_it
}

failed=0
step() {
    local name=$1
    shift
    if (( failed && ! always )); then
        echo "SKIP: $name"
    elif "$@"; then
        echo "PASS: $name"
    else
        echo "FAIL: $name"
        failed=1
    fi
}

always=0
step 'Check Rust, Xcode and Metal' check_tools
step 'Build the window and read a ticket' build_window
step 'Build the CLI alone and read the same ticket' build_cli
step 'Updater enrollment and scheduled check-in (scratch home)' check_updater
step 'Compile workspace tests without opening a window' cargo test --workspace --locked --no-run
step 'Platform tests' cargo test --locked -p docket-platform --features window
step 'Herdr snapshot timing and history' cargo test --locked -p docket-core --test herdr_snapshot

if [[ ${1-} == --full ]]; then
    # Like the workflow's always(), run every requested suite even after a failure.
    always=1
    step 'Core tests' cargo test --locked -p docket-core
    step 'CLI tests without the window' cargo test --locked -p docket-cli --no-default-features --target-dir target/cli
    step 'Window tests (offscreen; may not run without a display)' cargo test --locked -p docket-window
fi
exit "$failed"
