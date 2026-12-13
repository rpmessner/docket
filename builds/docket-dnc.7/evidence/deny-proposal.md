# GPUI 0.3 policy proposal (unapplied)

In `[licenses]`, add these exact-version exceptions. Each row admits only that release under the stated licence; upgrades need review. No global licences added.

```toml
exceptions = [
  { crate = "arrayref@0.3.9", allow = ["BSD-2-Clause"] },
  { crate = "cbindgen@0.28.0", allow = ["MPL-2.0"] },
  { crate = "dwrote@0.11.5", allow = ["MPL-2.0"] },
  { crate = "exr@1.74.3", allow = ["BSD-3-Clause"] },
  { crate = "lebe@0.5.3", allow = ["BSD-3-Clause"] },
  { crate = "libloading@0.8.9", allow = ["ISC"] },
  { crate = "option-ext@0.2.0", allow = ["MPL-2.0"] },
  { crate = "sha1_smol@1.0.1", allow = ["BSD-3-Clause"] },
  { crate = "subtle@2.6.1", allow = ["BSD-3-Clause"] },
  { crate = "tiny-skia@0.12.0", allow = ["BSD-3-Clause"] },
  { crate = "tiny-skia-path@0.12.0", allow = ["BSD-3-Clause"] },
]
```

In `[bans]`, add this key before `deny`. One root covers GPUI itself too. Excludes that version's entire dependency tree (including shared nodes and future transitive additions) from duplicate-version counting only. Other versions outside the tree still count. This is broader than just today's 29 duplicate families.

```toml
skip-tree = [{ crate = "gpui_platform@0.3.0" }]
```

Replace only the `anyhow` entry inside `deny`. Each wrapper name permits that direct importer, at any version, to depend on anyhow. Docket crates are not permitted importers.

```toml
  { crate = "anyhow", reason = "typed errors only", wrappers = [
    "gpui", "gpui_http_client", "gpui_platform", "gpui_platform_apple",
    "gpui_platform_ios", "gpui_platform_linux", "gpui_platform_macos",
    "gpui_platform_web", "gpui_platform_windows", "gpui_renderer_d3d11",
    "gpui_renderer_wgpu", "gpui_util",
  ] },
```

Verified from docket-window with cargo-deny 0.22.3: `/usr/sbin/mise exec -- cargo deny --locked --offline --config /tmp/tmp.YKpXfpRvWQ/deny.toml check` exited 0, `advisories ok, bans ok, licenses ok, sources ok` (cached advisory DB). No warnings. No changes to tracked deny.toml.
