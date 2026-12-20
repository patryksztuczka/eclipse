---
name: principle-test-behavior-not-implementation
description: Apply when you write, change, review or keep a test. Assert what the code's users can observe, so the test fails when that behavior breaks and keeps passing when only the internals change.
disable-model-invocation: true
---

# Test behavior, not implementation

A test is a claim about what the code does for its users: a caller of a public function in `onionite-protocol`, the app's model, a person at the panel. Behavior is what they can observe: the returned value, the typed error and its variant, the bytes a Request encodes, what the keyboard holds when read back, what a scene shows. Implementation is what they cannot: private helpers, the order of internal calls, which function did the work.

## Two imagined edits

Judge every test against both:

- **Break the behavior.** Return a wrong value, skip the write, write twice. If the test still passes, it proves nothing. Usual causes: an assertion looser than the contract, an expected value computed by the code under test, an assertion on data the test built itself.
- **Change the internals.** Keep every observable result and restructure the code underneath. If the test now fails, it is pinned to the implementation and catches no bug.

Keep a test that catches the first edit and survives the second. Rewrite or delete the rest.

## In this repo

- Drive the code through its public seam: `Reply::from_report` and `answering`, `Request::encode`, `Keymap`, `LightingRecord`, a method on `State` or `Settings`. Derive the expected value from the requirement or from what the keyboard recorded, not from a run of the code.
- Assert the error variant callers branch on (`ReplyError::WrongEcho`), not the message text no caller reads.
- Protocol tests decode the replies recorded from a real keyboard in `crates/onionite-protocol/tests/fixtures/`, not bytes the test made up, wherever a recorded reply exists. The bytes a Request encodes are behavior, because the keyboard reads them. Settings tests use `Settings::memory()` in place of the prefs file.
- When the promise is "never does X", pair the test with a case where X happens, so the test shows it can see X.

The rules for writing the test itself are in `CODING_STANDARDS.md` and the existing tests in `crates/onionite-protocol/tests/`.
