<p align="center">
  <img alt="NoteCraft Diagnostic" src="docs/notecraft-social-light.png" width="100%">
</p>

<h1 align="center">NoteCraft Diagnostic</h1>

<p align="center">
  <b>See what NoteCraft sees.</b> Start the real app, reproduce a problem, and send a support report.
</p>

<p align="center">
  <a href="https://github.com/AlienTechSoftware/NoteCraft-diagnostic/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/AlienTechSoftware/NoteCraft-diagnostic?color=6E3FA6&label=download"></a>
  <a href="https://github.com/AlienTechSoftware/notecraft"><img alt="NoteCraft" src="https://img.shields.io/badge/NoteCraft-main%20app-7A45B8"></a>
</p>

---

## What it is

NoteCraft Diagnostic is a launcher for the **real** NoteCraft app. It has NoteCraft's colours,
logo and theme picker, so it feels like NoteCraft, but NoteCraft's own window and first-run
dialog are what get tested. It never links NoteCraft's code; it starts `notecraft.exe` as a
separate process and writes a timestamped log of what it does.

It ships two ways, from this one repository:

- **Inside NoteCraft:** Help > Run diagnostics (planned). Built from the shared core crate.
- **Standalone:** a download for when NoteCraft will not start at all. See Downloads below.

## Downloads

Each release has the standalone app for every desktop platform, plus `SHA256SUMS.txt`:

| Platform | File |
|---|---|
| Windows (installer) | `NoteCraft-Diagnostic-<version>-windows-x64.msi` |
| Windows (portable) | `NoteCraft-Diagnostic-<version>-windows-x64.zip` |
| macOS (signed and notarized) | `NoteCraft-Diagnostic-<version>-macos-universal.zip` |
| Linux | `NoteCraft-Diagnostic-<version>-linux-x64.tar.gz` |
| FreeBSD | `NoteCraft-Diagnostic-<version>-freebsd-x64.tar.gz` |

## Use it

1. Put the launcher beside `notecraft.exe`, or set `NOTECRAFT_EXE` to its path.
2. Open **NoteCraft Diagnostic**.
3. Press **First-time use** to start NoteCraft with its first-run dialog, or **Start normally**.
4. Reproduce the problem, then press **Add marker to log** where it happens.
5. Send `probe-log.txt`. It is written next to the launcher.

The launcher's band has the Light/Dark theme picker, the same 14 themes as NoteCraft.

## Build from source

```
run.cmd                                    # Windows: build the launcher and open it
cargo run --release --manifest-path dialog-test\Cargo.toml
run-notary.cmd                             # the Apple notarization sample
```

Layout:

| Folder | What it is |
|---|---|
| `dialog-test/` | The launcher (the standalone app). |
| `core/` | `diagnostic-core`: theme and telemetry. A leaf crate; never depends on NoteCraft. |
| `sample/` | The notarization sample app, used by the Apple workflow. |
| `packaging/windows/` | The WiX source for the standalone MSI. |
| `.github/workflows/` | Release builds, and the Apple notarization runs. |
| `docs/work/` | The plan for shipping the diagnostic with NoteCraft. |

## Releases

Run **Diagnostic release** from Actions with the version (for example `0.0.38`). The version must
match `dialog-test/Cargo.toml` and `core/Cargo.toml`, or the run stops. It builds all five
artifacts and publishes one release. Releases are manual only.

## Notarization lab

The `sample/` app and **Notary diagnostic** workflow submit a tiny sample to Apple, so we can time
Apple's answer and see the full status and log. It is not a product.

- Run: Actions > "Notary diagnostic" > Run workflow, then choose `zip` or `dmg`.
- The run polls Apple every 30 seconds and stops after 60 minutes.
- Secrets live in the `macos-signing` environment: `APPLE_DEVELOPER_ID_P12` (base64),
  `APPLE_DEVELOPER_ID_P12_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_TEAM_ID`, `APPLE_ID`,
  `APPLE_APP_PASSWORD`. Values are never stored in this repo.

## Brand and licence

NoteCraft's logo and banner come from [notecraft-assets](https://github.com/AlienTechSoftware/notecraft-assets).
The koala artwork is not covered by the project's MIT or Apache licence; see NOTICE there.
