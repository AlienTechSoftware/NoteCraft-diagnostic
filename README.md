# NoteCraft-diagnostic

Private lab for the macOS notarization problem in `AlienTechSoftware/notecraft`. It submits a tiny
sample app to Apple, so we can time Apple's answer and see the full status and log. It is not a
product, and it has no link to the NoteCraft release.

- Run: Actions > "Notary diagnostic" > Run workflow, choose `zip` (the .app zip, like WordCraft) or `dmg` (like NoteCraft).
- The run polls Apple every 30 seconds, prints a timestamp and the status each time, and stops after 60 minutes.
- Secrets needed (repo settings): `APPLE_DEVELOPER_ID_P12` (base64), `APPLE_DEVELOPER_ID_P12_PASSWORD`,
  `APPLE_SIGNING_IDENTITY`, `APPLE_TEAM_ID`, `APPLE_ID`, `APPLE_APP_PASSWORD`. Values are never stored in this repo.
