---
name: principle-boundary-discipline
description: Apply when wiring validation, decoding, error handling or a new way in or out of the app. Parse and guard at the system's edges, trust the types inside, and keep the logic in pure functions.
disable-model-invocation: true
---

# Boundary discipline

Validate where data enters the system. Inside, trust the types. Validation scattered through the call chain is noise, repeats itself and still misses the one place that mattered.

## The edges in this repo

| Edge                      | Where it is parsed                                                                                                                  |
| ------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| HID reports               | `Reply::from_report` and `Reply::answering` in `onionite-protocol`, then `Keymap`, `Action` and `LightingRecord`; hidapi failures become `onionite_hid::Error` |
| settings on this computer | `apps/onionite/src/settings.rs` reads `rune::prefs` into `Role` and booleans once, at load                                           |
| backup files              | `write_backup` in `apps/onionite/src/device.rs` writes Replies in the fixture format; code that reads one decodes it into `Reply`    |

## Rules

- Decode once, at the edge, into the glossary's types. Inside, take the decoded type and do not check it again.
- Do not pass the edge's own representation inward or outward: no raw report bytes, `HidDevice` or `Prefs` in a signature outside the code that owns them. Nothing past `onionite-protocol` indexes a report. Expose the domain type.
- The worker in `device.rs` sends a Request, decodes the Reply and hands the result to `State`. Logic in the worker is logic that cannot be tested without a keyboard.
- Work that does not talk to the keyboard is a pure function in `onionite-protocol` or `model.rs`, tested without one.

Two questions settle most cases. "Is this data crossing an edge right now?" If not, the check is redundant. "Could this be a pure function the shell just calls?" If yes, extract it.
