<!--
Use a Conventional Commit title in plain language, such as
"fix(protocol): refuse a keymap reply for the other layer". The PR title check accepts only the
types in scripts/conventional-commit.mjs. Write every section from the final diff. Solve one
underlying problem; split independent fixes into their own pull requests.
-->

## Problem

<!-- What is wrong or missing, in a sentence or two, and why it matters. For a bug: what the
keyboard or the panel did, what it should have done, the firmware version. -->

## Change

<!-- How this solves the problem and the tradeoffs a reviewer should weigh. Name the ADR it
records or follows. Say whether it sends anything new to the keyboard. -->

## Verification

<!-- Evidence, not a claim. Paste each command you ran with the lines of its output that show the
result. For a UI change, the cargo xtask snap pictures before and after. For a protocol change,
what you read from or wrote to a real keyboard, and that you put it back. Write "inconclusive"
next to anything you could not run, and say why. Example:

$ cargo xtask verify
test result: ok. 13 passed; 0 failed
$ cargo run -p onionite-hid --example read: firmware 20.28, active Profile 3
-->
