## Summary

Tickets: docket-lqi.26

Design: docket-lqi.26 docket-q-6238b231028e7bad 6eaf0308bec0c3e24578332db43ccbb804fd7d9eadacd045a87a3970c6f15d95 Ticket D

Docket gets its own icon, Ticket D as picked: Docket.app on the Mac showed the blank app icon, and the Linux launcher used a text editor icon.

```text
builds/docket-lqi.26/render.py   original vector artwork -> every size, regenerated, never hand-edited
mac     Docket.icns (16 to 1024, normal and Retina) -> Contents/Resources, CFBundleIconFile,
        copied before signing, bundle touched so Finder refreshes; reinstall keeps it
linux   org.docketapp.Docket in the user hicolor theme (PNG 16 to 512 + SVG);
        the desktop entry names it; reinstall repairs missing sizes
```

Visual change: docket-lqi.26/mac: Docket.app shows Ticket D in the Dock, Finder and Launchpad instead of the blank app icon
Visual change: docket-lqi.26/linux: the Linux launcher shows Ticket D instead of a text editor icon

## Evidence

Captured: 1f3b796e262759a8baf5c5fbc0f505fea23f9df2 0d7de8b2a677905c94bb00f2f812ec80ad251830

- Regenerated sheets match the picked pictures with zero differing pixels; regenerating leaves no diff.
- Mac installer test failed first on the missing CFBundleIconFile; four installer tests now pass, including three reinstalls in a scratch home and byte agreement between the ICNS and the PNGs.
- Five launcher tests pass; `desktop-file-validate` passes and GTK resolves 16 through 512 from the installed theme.
- `scripts/gate.sh` exited 0.
- Not verified yet: Finder, Launchpad, the running Dock and signing on a real Mac; work_mac's docket session checks that before merge.

## Merge Danger

**Door:** two-way

**Blast Radius:** installers

🤖 Generated with [Claude Code](https://claude.com/claude-code)
