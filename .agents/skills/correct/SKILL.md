---
name: correct
description: Turn a correction into a check that runs on every change. Use when the user corrects an agent for something an agent has been corrected for before, says "again", "znowu", "how many times", types /correct, or when a review finds a mistake that a rule in AGENTS.md or CODING_STANDARDS.md already forbids.
---

# Correct

A correction given in chat lasts one session. This skill moves it to the strongest place that can hold it, so the next agent cannot make the same mistake.

## 1. Name the rule

Write the rule as one sentence a reviewer could check against a diff: "Code outside `onionite-protocol` never indexes a report; it uses the decoded `Reply`." Find the commit, diff or message where the mistake happened and keep it: it becomes the test case.

## 2. Pick the strongest enforcer that can hold it

Go down this list and stop at the first that can express the rule:

1. **A type or the code itself.** A newtype such as `Profile`, an enum with no variant for the forbidden case (`Request` has none for the bootloader), a private field, a deleted `pub`. The wrong code no longer compiles.
2. **A clippy or rustc lint.** A lint clippy or rustc already has, added to `[workspace.lints]` in `Cargo.toml` at `deny`. `cargo xtask verify` runs clippy with `-D warnings`.
3. **A check in `xtask`.** A function in `xtask/src/main.rs` called from `verify`, the way `comments` is. The message says what to do instead and links the ADR or skill that explains why.
4. **A test or a hook.** A `cargo test` test, or a Git or Claude Code hook.
5. **A skill.** Steps that need judgement, such as how to drive the app or how to review.
6. **A sentence in AGENTS.md or a reference.** Only when nothing above can express it. Keep it to one line.

Adding a rule or raising a lint is yours to do. Loosening `[workspace.lints]`, `xtask/`, hooks or CI needs asking first (AGENTS.md, Autonomy).

## 3. Prove the enforcer catches the real mistake

Reproduce the original mistake against the new check and paste the failing output. A rule that has never failed has not been tested. For a lint or an `xtask` check, paste its output on the original code; for a test, paste the failing run.

Then fix every existing violation in the repo, so the check lands green.

## Report

End with the rule, the enforcer, the failing output from step 3 and the files changed. Do not say the correction is fixed without that output.
