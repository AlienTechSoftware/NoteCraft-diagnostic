# Shipping the diagnostic with NoteCraft

Status: owner direction, 2026-12-17. For the local agent implementing this plan.
Scope: the diagnostic app (`dialog-test/`) in this repo, plus the NoteCraft changes that
ship it. Work in this repo comes first.

## Decision

Desktop only: Windows, macOS, Linux, FreeBSD. No Android, iOS, or web diagnostic.

Ship the diagnostic two ways, from one shared core:

1. **Embedded in the desktop app.** Help > Run diagnostics. Covers the normal case: the app
   starts, and something looks wrong.
2. **Standalone installer/download from this repo** (`NoteCraft-diagnostic`). Covers the case
   the embedded copy cannot: the app will not start at all.

Options from the shipping discussion: 1 (separate exe in the installer), 4 (separate download),
5 (Help menu entry). The embedded copy is the "Help menu" part; the standalone is "separate
download".

## No circular dependency

The circle this avoids: the installer ships the diagnostic, so `notecraft` depends on
`NoteCraft-diagnostic`; the diagnostic reads NoteCraft's version, settings and log, so it depends
on `notecraft`. Shared code such as `theme.rs` makes both depend on each other.

How to break it:

1. **One diagnostic core crate, owned by this repo.** Theme, telemetry, probe collection,
   report/bundle format. It depends on neither the app nor the installer. Only leaf crates.
   Never link NoteCraft's crates.
2. **Two thin shells over that core.** The embedded shell in `notecraft` and the standalone exe
   here. Both pin the same core crate version. No copy-paste of diagnostic code into the app;
   a copied embed drifts from the standalone.
3. **`notecraft` pins the standalone release, like assets.** `diagnostic.lock` in `notecraft`:
   version plus checksum of the diagnostic release artifact. The installer includes that
   artifact. Main CI does not build the diagnostic from source.
4. **Runtime contract only, versioned.** `notecraft.exe --version`, `settings.toml`, and
   `notecraft.log` are read as plain files. Unknown fields are ignored. A version mismatch
   warns and still runs; it never blocks.
5. **Fixed release order.** Diagnostic release first, then the pin-bump change in `notecraft`.
   Never the reverse, and never trigger a diagnostic build from a NoteCraft release.
6. **Diagnostic CI uses a fake `notecraft.exe` stub** for the smoke test (starts, writes
   `probe-log.txt` with a START line). No real app checkout needed.

Result: no compile-time dependency in either direction. Only pins and file formats cross the
repository boundary.

## Platform notes

- Windows: standalone exe beside `notecraft.exe`, plus a separate zip.
- macOS: the standalone needs a signed, notarized app bundle.
- Linux and FreeBSD: standalone binary in the release tarball or zip.
- Embedded copy ships inside the normal desktop package on all four.

## Open decisions (owner)

- [ ] May PRs be opened against `AlienTechSoftware/notecraft` main for the installer, Help menu,
      and embedded shell?
- [ ] Release trigger for the diagnostic artifact: manual, or on every tag?
- [ ] Code signing for the standalone exe, matching the installer signing.

## Diagnostic app (this repo)

- [ ] Move `theme.rs` (and telemetry) into the shared core crate. Until then, keep the copy
      marked as a copy of NoteCraft's `crates/ui-egui/src/theme.rs`, and remove one line that
      egui 0.38 lacks (`code_bg_color`).
- [ ] Find NoteCraft by relative path first (`..\notecraft.exe` or the same folder), then fall
      back to the current absolute path. The absolute path is a dev-only default.
- [ ] Read NoteCraft's `--version` and warn on a mismatch with the version the launcher expects.
- [ ] Collect the window-frame facts at start and log them: NoteCraft's `window_frame` setting
      (from `settings.toml` in `%APPDATA%\NoteCraft`), the graphics backends it will use (OpenGL
      or DX12), the present mode, the GPU adapter name and driver, the Windows version, and the
      DPI scale. Needed because NoteCraft forces the system title bar when OpenGL may be used
      (PR #1014, issue #805), so the setting alone does not explain a double header.
- [ ] Read NoteCraft's own `notecraft.log` for the `present mode` and start-up lines, so reports
      include what NoteCraft itself logged.
- [ ] Add `dialog-test/README.md`: what it is, how to run it, where the log is, and how to send it.
- [ ] Release workflow (GitHub Actions, `windows-latest` first): build `--release`, zip the exe,
      assets and README as `NoteCraft-Diagnostic-<version>.zip`, attach it to a GitHub release.
      Add macOS, Linux and FreeBSD builds after Windows works.
- [ ] Smoke test in CI against the fake `notecraft.exe` stub: the exe starts and writes
      `probe-log.txt` with a START line (no UI).

## NoteCraft changes (blocked on the open decisions above)

- [ ] Installer: include the diagnostic exe, pinned by `diagnostic.lock`, in the same folder as
      `notecraft.exe`.
- [ ] Help menu: "Run diagnostics" starts the exe beside the app. If it is missing, show a
      message with the download link from this repo's releases.
- [ ] Embedded shell: a thin shell over the same core crate, not a copy of the diagnostic code.

## Scope, from issue #1 and its comment (2026-12-17)

The diagnostic is two things, both in this plan:

- **A dialog inside NoteCraft** (embedded shell): the in-app diagnostic and report flow, reached
  from a support menu.
- **A standalone tool** (this repo): the launcher and the same report bundle, for when the app
  will not start.

Neither alone ships the feature. Issue #1 (in-app "Report a bug" with a screenshot selfie and
annotation) is part of the diagnostic, not a separate feature.

### Report-a-bug, in the core crate

- [ ] Report bundle format in `core/`: version, platform, log excerpt, window facts, and an
      optional screenshot with annotations. Versioned, so the app and the standalone write the same file.
- [ ] Private by default: the user reviews the annotated image before anything leaves the machine.
      Redact paths and names from the log. Notebook content is attached only when ticked.
- [ ] Offline queue: a report written without network waits and is sent on Retry.
- [ ] Public route: a prefilled GitHub issue draft. No tickets server (per the issue #1 proposal).
- [ ] Annotation: a simple draw-over tool on the screenshot (rectangle, arrow, text).

### Support menu and the Discord button (NoteCraft, blocked on the owner's decisions)

- [ ] Hide the Discord button from the header into a support menu, as SolidCraft does (issue
      comment from Discord feedback, Dec 15).
- [ ] The support menu holds: Documentation, Run diagnostics, Report an issue, Join the Discord.
- [ ] Both NoteCraft PRs (diagnostic tool here, integration in `notecraft`) are needed together;
      the `notecraft` PR is the menu and the embedded shell.

## Done when

- Help > Run diagnostics works from an installed desktop NoteCraft.
- The standalone download runs with no dev checkout and no working app.
- Both report the same diagnostic core version.
- Updating the diagnostic is: release here, then bump `diagnostic.lock` and the core crate pin
  in `notecraft`. Nothing else.
- The log file lands next to the exe, as today.
- A bug report can be written, reviewed, and sent (or queued offline) from both the app and the standalone.
