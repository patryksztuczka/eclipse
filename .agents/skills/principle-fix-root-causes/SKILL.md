---
name: principle-fix-root-causes
description: Apply when debugging or fixing a bug. Trace the symptom back to the first place the system did something wrong and fix it there. A guard, retry or catch is a fix only when the state it handles is legitimate.
disable-model-invocation: true
---

# Fix root causes

The symptom is where a wrong state became visible. The root cause is the first place the code made a wrong decision, or failed to handle a state it should handle. Fix that place. A fix at the symptom hides the evidence and leaves the fault free to surface somewhere else.

## How

1. Reproduce first, on the surface where the bug shows: the panel with `cargo run -p eclipse` and the keyboard plugged in, a scene through `cargo xtask snap` or `cargo run -p eclipse -- --tree target/tree.json --scene <scene>`, what the keyboard stores through `cargo run -p eclipse-hid --example read`. A unit test proves a branch, not that the bug is gone.
2. Ask "why" at each step until the answer is a wrong decision in the code, not a consequence of an earlier one.
3. When stuck, look at the real state: the Reply bytes in a backup file or from the `read` example, the decoded value, the `State` the view drew from. Do not guess.
4. Decide whether the state that triggered the symptom is legitimate.
   - It is: the code that broke on it is the root cause, and handling the state there is the fix.
   - It is not: find what produced it. A check where it broke only hides the bug.
5. Look for the pattern, not the instance. Fix every place with the same fault in the same change.

## What hides a bug

`unwrap_or_default()` that turns an `Err` into a default value, a retry on an error that is not transient, `unwrap_or` on an `Option` that should always be `Some`, a clamped number, a swallowed `ReplyError`, an `.ok()` that drops the reason. Each one is a fix only when the state is legitimate and the fallback is a valid domain answer.

When a fix needs a paragraph to justify it, the code is wrong. When the deciding fact took a long dig to find, put that fact in the typed error and its message, the way `ReplyError::WrongEcho` names both commands, so it shows at first look.

Two fixes on the same premise that both failed: stop and use the `principle-attack-the-premise` skill.
