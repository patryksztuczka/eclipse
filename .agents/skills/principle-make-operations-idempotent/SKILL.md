---
name: principle-make-operations-idempotent
description: Apply when writing anything that mutates state and can be retried, re-run or interrupted, such as a write to the keyboard, a Profile switch, a preset, a settings change or an `xtask` step. It must reach the same end state no matter how often it runs or where the last run stopped.
disable-model-invocation: true
---

# Make operations idempotent

Requests get retried, the cable comes out halfway through a write, the app restarts, a person clicks twice. If what a half-finished run left behind changes what the next run does, every restart is a debugging session.

## The idea

Derive each step from the state that exists, not from what the previous run meant to do. Read the current state, compare it with the goal, apply only the difference. A step written that way finds nothing to do when it runs again.

## In this repo

- A keymap or lighting write sends the whole record, then reads it back, and the panel shows what the keyboard stored (Keyboard ADR 0001). Sending it twice leaves the same record.
- Auto switch reads the active Profile and sends a select only when it differs from the Profile for this computer's Role.
- A preset states the Action each Slot should hold, as the Mac layout in `presets.rs` does, never "swap what is there", so applying it twice gives the same Keymap.
- `cargo xtask setup` overwrites the hooks it installs instead of appending to them.

Anything a run leaves behind, such as a half-written Keymap or a stale `State`, must be recognisable by the next run, wherever the previous run stopped. Read the keyboard again instead of trusting what the app meant to write.

## Three questions

1. What happens if this runs twice in a row?
2. What happens if the previous run stopped at each possible point?
3. Does the next run reach the same end state?

If any answer is "it depends on what was left behind", add the step that reads the current state and reconciles it.
