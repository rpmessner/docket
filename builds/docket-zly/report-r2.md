## Tooltip placement

Hover the dimmed **Send answer** button. The shared tooltip opens above the button and clears the footer divider at both window sizes. No scratch window remains open.

## Evidence

Captured: 4f1725b9cc74706529515015f7b923b01a3135ab fe59b5d0cff566325324d191ff23679f321cb1ee

[Hover at 972×595](evidence/after-972x595-tooltip.png) · [Hover at 1642×685](evidence/after-1642x685-tooltip.png)

The original comparison files in [round one](report.md#evidence) keep their names. All after images were recaptured from the new head. The typed pairs still match pixel for pixel. In the empty pairs only the button changes.

## Checks

The placement assertion first failed on `tooltip overlaps Send answer` at `bf4d02ea`. All seven focused response tests passed at `fe59b5d0`, including the new assertion that the tooltip stays inside the card and above the button.

```sh
nice -n 19 env TMPDIR=/var/tmp/docket-zly/tmp XDG_DATA_HOME=/var/tmp/docket-zly/gate-merge-data MISE_DATA_DIR=/home/rpmessner/.local/share/mise MISE_AUTO_INSTALL=0 RUSTUP_TOOLCHAIN=1.101.0 CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked input_tests::card_titles::responses
```

The normal window build, `docket check`, format check and diff whitespace check passed. The full gate was not rerun for this follow-up; round one recorded its one known unrelated failure.
