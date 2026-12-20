# A native Rust app on Rune

**Status:** accepted, 2026-12-20.

The panel has to do three things a web page cannot do on every machine: open the keyboard's vendor HID interface on macOS without a browser that supports WebHID, keep running after its window closes so it can switch profiles when the keyboard is plugged in, and start at login. That rules out the boberstack template's TypeScript web stack, which this repository started from.

We write the panel in Rust. `onionite-protocol` holds the wire format as pure functions with no I/O, `onionite-hid` talks to the keyboard through hidapi, and `apps/onionite` draws the UI with [Rune](https://github.com/anomalyco/rune), a native GPU UI framework that also provides the menu bar icon, the windowless mode and the login item. Rune is pinned to one git revision in the workspace `Cargo.toml`, because it publishes no releases.

## Consequences

- A Rune upgrade is a deliberate change: bump the revision, run `cargo xtask verify` and `cargo xtask snap`, and look at the pictures.
- Rune renders scenes without a window (`--snap`, `--tree`), so UI changes are checked against the recorded keyboard replies in `crates/onionite-protocol/tests/fixtures/` instead of a live keyboard.
- The login item needs a bundled `.app` on macOS; an unbundled `cargo run` binary reports an error, which the Profiles tab shows.

## Considered options

- A WebHID page in Chrome: no background switching, no login item, and Safari and Firefox lack WebHID.
- Tauri or Electron around a web UI: two languages and a bundled browser for a single-window settings panel.
