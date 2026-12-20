---
name: principle-prove-it-works
description: Apply before saying a task is done. Check the real result directly, by running the feature, reading the actual value or inspecting the diff, not through a proxy, a self-report or "it compiles".
disable-model-invocation: true
---

# Prove it works

Unverified work has unknown correctness. Passing tests, a green `cargo check` or a subagent saying "done" are claims about the work, not the work.

## Check the real thing

- **A user-visible change**: `cargo xtask snap`, then look at `target/snaps/<scene>.png`; `cargo run -p eclipse -- --tree target/tree.json --scene <scene>` for labels and roles; `cargo run -p eclipse` with the keyboard plugged in for anything that talks to it.
- **A protocol change**: a test against the replies in `crates/eclipse-protocol/tests/fixtures/`, then `cargo run -p eclipse-hid --example read` on a real keyboard.
- **A write to the keyboard**: read the record back after the write and compare it with what you meant to store, then put back what you changed (AGENTS.md).
- **A subagent's work**: read its diff and rerun its command. Its summary is a claim.

When the check fails, suspect the way you observed before the system: a stale build, an old picture left in `target/snaps/`, another checkout's binary, the vendor's web panel holding the keyboard's interface.

## Script it when you can

The strongest proof is a command a reviewer can rerun, such as a test, a script or a `cargo` command, with its output pasted next to the claim. A one-off look is weaker.

Report what you ran and what it printed. If a check was skipped, say which one and why.
