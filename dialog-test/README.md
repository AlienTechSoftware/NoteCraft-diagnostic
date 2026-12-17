# NoteCraft Diagnostic

A launcher for the real NoteCraft app. Its window copies NoteCraft's look (theme, band, theme
picker, logo from notecraft-assets). It starts `notecraft.exe` as a child process, so NoteCraft's
own UI and first-run dialog are what get tested. It does not link NoteCraft's code.

## Run it

- From this repo: `run.cmd` builds the launcher and opens its window.
- Or: `cargo run --release --manifest-path dialog-test\Cargo.toml`.
- The NoteCraft exe defaults to the dev checkout path. Set `NOTECRAFT_EXE` to point at another one.

## Buttons

- **First-time use:** starts NoteCraft with `--first-use`, so its first-run dialog shows.
- **Start normally**, **Stop**: start or stop NoteCraft.
- **Add marker to log**: writes a marker line, to mark a point in a test run.
- **Open log folder**: opens the folder that holds the log.

## Where the log is

`probe-log.txt`, next to the launcher exe. Every line has the wall-clock time (unix ms), the
time since start, a category (START, LAUNCH, EXIT, STOP, THEME, MARK, CLOSE, PANIC, EXIT) and
the detail. The file is rewritten at each start.

## How to send it

Send `probe-log.txt` from the folder above. It holds window positions, the NoteCraft path and
events only. It is not sent anywhere automatically.
