# Recommendation: ship the diagnostic embedded and standalone, no circular dependency

Status: owner direction, 2026-12-17. For the local agent implementing
`TODO-shipping-the-diagnostic.md`.

## Decision

Desktop only: Windows, macOS, Linux, FreeBSD.
No Android, iOS, or web diagnostic.

Ship the diagnostic two ways from one shared core:

1. **Embedded in the desktop app.** Help > Run diagnostics.
   Covers the normal case: the app starts, something is wrong.
2. **Standalone installer/download from this repo**
   (`NoteCraft-diagnostic`). Covers the case the embedded copy cannot:
   the app will not start at all.

## The circular dependency, and how to break it

The circle:

- The NoteCraft installer ships the diagnostic exe, so `notecraft`
  depends on `NoteCraft-diagnostic`.
- The diagnostic launches NoteCraft and reads its version, settings,
  and log, so `NoteCraft-diagnostic` depends on `notecraft`.
- Shared code such as `theme.rs` makes both depend on each other.

Break it with one leaf core crate and versioned contracts only:

1. **One diagnostic core crate, owned by this repo.**
   Theme, telemetry, probe collection, report/bundle format.
   It depends on neither the app nor the installer.
   Keep the existing layering rule: depend only on leaf crates.
   Never link NoteCraft's crates.
2. **Two thin shells over that crate.**
   The embedded shell in `notecraft` and the standalone exe here.
   Both pin the same core crate version. No copy-paste of diagnostic
   code into the app; a copied embed will drift from the standalone.
3. **Main pins the standalone release, like assets.**
   `diagnostic.lock` in `notecraft`: version plus checksum of the
   diagnostic release artifact. The installer includes that artifact.
   Main CI does not build the diagnostic from source.
4. **Runtime contract only, versioned.**
   `notecraft.exe --version`, `settings.toml`, and `notecraft.log`
   are read as plain files. Unknown fields are ignored.
   A version mismatch warns and still runs; it never blocks.
5. **Release order is fixed.**
   Diagnostic release first, then the pin-bump change in `notecraft`.
   Never the reverse, and never trigger a diagnostic build from a
   NoteCraft release.
6. **Diagnostic CI uses a fake `notecraft.exe` stub** for the smoke
   test (starts, writes `probe-log.txt` with a START line).
   No real app checkout needed.

Result: no compile-time dependency in either direction.
Only pins and file formats cross the repository boundary.

## Platform notes

- Windows: standalone exe beside `notecraft.exe`, plus separate zip.
- macOS: standalone needs a signed, notarized app bundle.
- Linux and FreeBSD: standalone binary in the release tarball/zip.
- Embedded copy ships inside the normal desktop package on all four.

## Still owner decisions (from the TODO)

- May PRs be opened against `AlienTechSoftware/notecraft` main for the
  installer, Help menu, and embedded shell?
- Release trigger for the diagnostic artifact: manual, or on every tag?
- Code signing for the standalone exe, matching the installer signing.

## Done when

- Help > Run diagnostics works from an installed desktop NoteCraft.
- The standalone download runs with no dev checkout and no working app.
- Both report the same diagnostic core version.
- Updating the diagnostic is: release here, bump `diagnostic.lock`
  and the core crate pin in `notecraft`. Nothing else.
