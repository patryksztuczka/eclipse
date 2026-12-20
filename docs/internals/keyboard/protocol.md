# Protocol

What the code in `crates/onionite-protocol` cannot show. Learned from the vendor's web panel (software.darkproject.eu) and checked against firmware 20.28.

## Transport

- Requests go out as feature reports with report id 7 and 255 bytes of payload, on the `0xFF01` collection (interface 2). The answer is read back with a get-feature report; the keyboard needs about 20 ms, and `onionite-hid` retries six times, 40 ms apart.
- Opening this collection on macOS needs no Input Monitoring permission. The `0xFF00` collection sends an input report `0xF1` when the active profile changes, but reading it would need that permission, so the app polls the active profile every 700 ms instead.
- A reply's byte *n* is the write payload's byte *n − 1*: a read returns the record shifted by one behind the echoed command.

## Commands in use

| Command | Request | Reply |
| --- | --- | --- |
| `0x81` | active profile | byte 1: profile index, 0-based |
| `0x82 p` | lighting record of profile *p* | the record, written back with `0x02` |
| `0x83 p l` | keymap of profile *p*, layer *l* (1 base, 2 Fn) | 248 keymap bytes from byte 7 |
| `0x88` | version | vendor, product, firmware at bytes 9, 11 and 13 |
| `0x8B` | timing | byte 1 sleep minutes, byte 2 debounce ms |
| `0x01 p` | select profile *p* | |
| `0x02` | write a lighting record | |
| `0x03 p l` | write a keymap | |

The vendor panel also uses `0x04`/`0x05` (macros), `0x09` (snap tap), `0x0A`/`0x8A` (per-key colours) and `0x0B` (sleep and debounce). The app does not, yet. It never sends `0x30`, `0x32` or `0x01 0xFF` ([Keyboard ADR 0001](adr/0001-never-send-commands-that-can-brick-the-keyboard.md)).

## Traps

- The factory Fn layer in the vendor's JavaScript differs from what a new keyboard holds at Space, Insert and Home. `factory.rs` keeps the layer read from an untouched keyboard.
- Action kind 11 appears on Fn + 1, 2, 3 and 4 with codes 1, 2, 3 and 6 and is not in the vendor panel. It is shown as an unknown action and left alone.
- Speed is stored inverted (`5 − level`), and the breathing effect needs a flag the others leave at 8. `lighting.rs` hides both.
