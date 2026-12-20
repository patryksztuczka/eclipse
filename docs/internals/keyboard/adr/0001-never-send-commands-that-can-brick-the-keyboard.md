# Never send commands that can brick the keyboard

**Status:** accepted, 2026-12-20.

The vendor panel's protocol includes a jump to the bootloader (`0x30`), a firmware write (`0x32`) and a factory reset (`0x01 0xFF`). A wrong byte in the first two can leave the keyboard unusable, and nobody outside Dark Project can repair it. The third wipes every profile without a backup.

`onionite_protocol::Request` has no variant for any of them, so no code in this repository can encode them. Every write is followed by a read of the same record, and the panel shows the stored value, not the one it meant to write. The first time the app meets a keyboard it saves every reply to `backups/` next to its settings.

## Consequences

Adding a firmware update or a factory reset means changing this decision in a new ADR first.
