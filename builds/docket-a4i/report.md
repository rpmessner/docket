# docket-a4i — Review button location

Coordinator-built. `docket repo request`, the CLI skill text, the README and the spec said the owner finds Review <name> in "the repo row". The button is drawn by `machine_row` right of the machine tabs, only while Local is selected. All five places now say that.

Commit e06f3ee7. `cargo test -p docket-cli --no-default-features --test onboarding`: 2 passed. Full gate runs at publish.
