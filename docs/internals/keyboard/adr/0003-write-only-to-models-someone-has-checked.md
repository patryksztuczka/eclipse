# Write only to models someone has checked

**Status:** accepted, 2026-12-20.

The vendor's panel drives about 25 models with one class and one set of commands, and tells them apart only by the USB product string. So Eclipse can talk to all of them. But every record layout in the code (the keymap slots, the factory keymap, the byte offsets in the Profile settings) was checked on one keyboard: the owner's Onionite V2, `DPKB_ONIONITE_87_ANSI_BL`, firmware 20.28. A Violet or an ISO Fuji may put a key in another slot or keep a byte somewhere else. A write would then store a keymap or lighting nobody meant, and only the vendor's panel could put it back.

Eclipse names every model of the family in one table, and each entry says whether someone has checked it on a real keyboard. It reads any keyboard of the family and shows what it read. It writes, and that includes selecting a Profile and the Auto switch on connect, only to a checked model. The rule sits in two places: the model in the app ignores clicks that would write, and the keyboard worker refuses write Commands and reports the refusal, so a bug in one still cannot reach the keyboard.

## Consequences

- Owners of other models get a read-only panel until their model is checked. Checking a model means recording its replies (the backup Eclipse saves on first contact), adding them as a fixture with the tests the Onionite V2 has, trying a write and its read-back on that keyboard, then marking the model checked in the table.
- A keyboard whose product string is in no entry is read the same way, named by its product string, and never written.
- Eclipse draws only the 87-key ANSI layout. ISO models show no keyboard picture rather than a wrong one.

## Considered options

- Write to every model of the family, as the vendor's panel does: one fixture is not enough evidence for 25 models.
- Refuse to open models that are not checked: reading cannot change the keyboard, and the backup it writes is what checking a model starts from.
