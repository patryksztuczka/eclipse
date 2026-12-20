# Keyboard glossary

The words the code uses for a Dark Project keyboard and its configuration. Code in `crates/` and `apps/eclipse` uses them as written here.

- **Keyboard**: one connected Dark Project keyboard of the vendor's common family, reached through its configuration interface. Its Model says which one it is; a Keyboard whose name is in no Model is an unknown model.
- **Model**: one keyboard of the common family, known by the exact name it reports over USB, with a display name and a physical layout. The Onionite V2 is one Model. See the [keyboard family](protocol.md#keyboard-family).
- **Checked model**: a Model someone has tried the app on with a real keyboard. The app writes only to a checked model and only reads the others ([Keyboard ADR 0003](adr/0003-write-only-to-models-someone-has-checked.md)).
- **Request**: one command the app sends, a 255-byte feature report with report id 7. Its first byte is the command; `0x8x` reads, `0x0x` writes.
- **Reply**: the feature report the keyboard returns for the last Request. Its first byte echoes the command. A Reply that answers another Request is refused.
- **Profile**: one of the three complete configurations stored on the keyboard, numbered 1 to 3. Exactly one is active, and the keyboard keeps it when it moves to another computer.
- **Active profile**: the Profile the keyboard uses right now.
- **Layer**: the Base layer (keys as pressed) or the Fn layer (keys pressed while Fn is held). Each Profile has both.
- **Keymap**: what every Slot of one Layer of one Profile does: 96 codes, 96 kinds, and a tail the app copies back unchanged.
- **Slot**: the position of a physical key in a Keymap. `layout.rs` maps each **Physical key**, named by its W3C `code` (`AltLeft`, `KeyM`, `Fn`), to its Slot.
- **Action**: what a Slot does: a key (a HID usage), a combo (modifiers plus a usage), a media key, a mouse button, a profile step, a macro, a firmware function, or nothing.
- **Firmware function**: an Action the keyboard performs itself, such as Fn, the Windows mode and the Mac mode. The app shows unknown ones by number.
- **Factory keymap**: what a Layer holds out of the box. Keys that differ from it are marked in the panel.
- **Profile settings**: the per-Profile record that holds the Lighting, the debounce time and settings the app does not read yet, such as the polling rate and input latency. The app writes the parts it does not change back as it read them.
- **Lighting**: the Effect, brightness, speed, direction and colour of one Profile, the part of its Profile settings the Lighting tab edits.
- **Effect**: one of the fifteen lighting animations, from Wave to Per-key.
- **Mac layout**: the panel's preset that swaps the left Alt and Windows keys in one Profile ([Keyboard ADR 0002](adr/0002-a-mac-layout-in-a-profile-not-the-firmware-mac-mode.md)).
- **Role**: the computer a Profile is for, Windows or Mac, kept on this computer only. Each Role belongs to at most one Profile.
- **Auto switch**: selecting the Profile whose Role matches this computer whenever the Keyboard connects.
