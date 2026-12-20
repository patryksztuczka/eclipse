# A Mac layout in a Profile, not the firmware's Mac mode

**Status:** accepted, 2026-12-20.

The firmware has its own Mac mode (Fn + M, back with Fn + W). It swaps Alt and the Windows key on both sides of the space bar, so the right Alt becomes a right Command and Polish letters typed with right Option (the macOS "Polski" layout) stop working. That was the reason the owner ran Karabiner.

The panel's Mac layout is a keymap change in one Profile instead: the left Alt sends Left GUI (Command, next to the space bar) and the Windows key sends Left Alt (Option). The right Alt stays Right Alt, which macOS reads as right Option, so `ą`, `ę`, `ł` and the rest type the same way as AltGr on Windows. Each computer gets its own Profile, and the app selects it when the keyboard connects.

## Consequences

- The firmware's Mac mode must stay off (Fn + W), or the two swaps cancel out on the left and break the right.
- The keyboard keeps the active Profile when it moves to another computer. On a computer without the app, the Windows Profile has to be chosen on the keyboard itself: with the app running there too, or with a Fn-layer key set to Next profile. Whether the unknown kind-11 actions on Fn + 1, 2 and 3 select a Profile is not yet known ([protocol](../protocol.md#traps)).

## Considered options

- Karabiner on the Mac: the extra program this project exists to remove.
- A per-OS remap in the app at runtime: needs Input Monitoring and a background process to type anything.
