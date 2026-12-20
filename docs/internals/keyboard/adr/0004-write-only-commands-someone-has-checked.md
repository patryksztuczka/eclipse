# Write only commands someone has checked

**Status:** accepted, 2026-12-20.

[Keyboard ADR 0003](0003-write-only-to-models-someone-has-checked.md) stops writes to a model nobody has tried. It says nothing about the commands. The protocol crate now encodes per-key colours, macros, repeat modes, snap tap and the sleep and debounce write, and all of it was read from the vendor's JavaScript. No keyboard has answered one of those commands yet. The vendor's own repeat mode write looks misaligned, so copying its code is no proof. A wrong byte in such a write would store something only the vendor's panel can put back, on the one keyboard the owner has.

Each kind of Request is a checked command or not, and the protocol crate says which in one exhaustive match, so a new Request cannot be added without a decision. The worker sends a write only when both the Model and every command the write sends are checked. Otherwise it reports the refusal, the same way it refuses writes to an unchecked model. The rule sits in the worker, not in a control, so it holds for every port, the simulated keyboard included. A read changes nothing on the keyboard, so the worker sends an unchecked read when the user opens what it reads. Unchecked reads stay out of the backup and out of connecting, so a keyboard that does not answer one still connects and still gets its backup.

## Consequences

- Checking a command means recording its replies from a real keyboard, adding them as a fixture with a test, trying the write and its read-back on that keyboard, and then marking the command checked.
- The simulator answers and stores unchecked commands, so tests can drive them; only the worker's rule keeps them away from a keyboard.

## Considered options

- Let a checked model take every command the protocol crate encodes: the model was checked with keymaps and Profile settings, not with these records.
- Leave the unchecked commands out of `Request` until a keyboard confirms them: the simulator, the recordings and the panel could not use them either, and the work of checking one would start from nothing.
