# TODO: ship the diagnostic with NoteCraft

Plan for the diagnostic app (`dialog-test/`). Options 1, 4 and 5 from the shipping discussion:

1. Separate exe next to `notecraft.exe` in the installer.
4. Separate download (zip) published from this repo, for support.
5. Help menu entry "Run diagnostics" in NoteCraft, which starts the exe beside the app.

Work in this repo comes first. The NoteCraft changes (installer, Help menu) need a decision
from the owner before they start.

## Decisions still open

- [ ] Repos: may PRs be opened against `AlienTechSoftware/notecraft` main for the installer and Help menu? (owner)
- [ ] Platforms: Windows only first, or macOS too? macOS needs a signed app bundle and notarization. (owner)
- [ ] Release trigger for the diagnostic zip: manual, or on every tag. (owner)

## Diagnostic app (this repo)

- [ ] Find NoteCraft by relative path first (`..\notecraft.exe` or same folder), then fall back to the
      current absolute path. The absolute path is a dev-only default.
- [ ] Show the NoteCraft version the launcher expects, and warn when the found app reports another
      version. Needs NoteCraft to print its version (for example `notecraft.exe --version`).
- [ ] Keep the layering rule: depend only on leaf crates (`theme.rs`, telemetry). Never link NoteCraft's crates.
- [ ] Move `theme.rs` into a shared crate once the owner picks where it lives (see shipping discussion).
- [ ] Add `dialog-test/README.md` covering: what it is, how to run it, where the log is, and how to send it.
- [ ] Release workflow (GitHub Actions, `windows-latest`): build `--release`, zip the exe, assets
      and README as `NoteCraft-Diagnostic-<version>.zip`, attach it to a GitHub release.
- [ ] Code signing for the exe, if the NoteCraft installer is signed (check with owner).
- [ ] Smoke test in CI: the exe starts and writes `probe-log.txt` with a START line (no UI).
- [ ] Collect the window-frame facts at start and log them: NoteCraft's `window_frame` setting
      (read from `settings.toml` in `%APPDATA%\NoteCraft`), the graphics backends it will use
      (OpenGL or DX12), the present mode, the GPU adapter name and driver, the Windows version and
      DPI scale. Needed because NoteCraft forces the system title bar when OpenGL may be used
      (PR #1014, issue #805), so the setting alone does not explain the double header.
- [ ] Have the launcher read NoteCraft's own `notecraft.log` for the `present mode` and start-up lines,
      so reports include what NoteCraft itself logged.

## NoteCraft changes (blocked on the owner's decisions)

- [ ] Installer: include `NoteCraft-Diagnostic.exe` in the same folder as `notecraft.exe`.
- [ ] Help menu: "Run diagnostics" starts the exe beside the app. If it is missing, show a message
      with the download link from this repo's releases.

## Done when

- The diagnostic zip downloads from a GitHub release and runs without the dev checkout.
- From an installed NoteCraft, Help > Run diagnostics opens the launcher and starts NoteCraft.
- The log file lands next to the exe, as today.

## Recommendation (owner, 2026-12-17)

Desktop only (Windows, macOS, Linux, FreeBSD). Embed the diagnostic in the
app and keep this repo as the standalone installer, both over one shared
core crate, so there is no circular dependency. Full text:
[RECOMMENDATION-shipping-the-diagnostic.md](RECOMMENDATION-shipping-the-diagnostic.md).
