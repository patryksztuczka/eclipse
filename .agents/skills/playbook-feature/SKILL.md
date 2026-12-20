---
name: playbook-feature
description: Build new or changed behaviour from a named data shape. Ground in the code, settle the shape with the architect skill, plan who does what, implement through a delegate, verify on the real surface and land small ordered commits. Use when the user asks for a new feature, a new command to the keyboard, a screen or a control, or a change to what the product does.
---

# Feature

You own the design: plan, review, verify. Delegate the typing, not the judgement.

Open a todo list with the eight steps.

1. **Ground.** Read `CONTEXT-MAP.md`, the context's `GLOSSARY.md` and ADRs, and the code the feature touches. Spawn read-only Explore subagents when it spans several modules or crates. Write down what exists and what must not break.
2. **Settle the shape.** Run the `architect` skill. Skip it only when the feature copies an existing pattern on purpose, and say which one.
3. **Plan the work.** Write four todo items, and keep each one with `n/a: <reason>` when it does not apply:
   - **Blocking first steps**: what must exist before anything runs in parallel, usually the types in `eclipse-protocol` with their test against the fixture replies, and the worker's `Command`.
   - **Independent workstreams**: slices that touch disjoint files, such as the protocol record and the view that shows it.
   - **Shared state**: anything two workers would both write. Give each its own file or slice; serialise only when one writer is a real rule.
   - **Smallest safe split**: if one worker is best, say why.
4. **Implement through a delegate.** Hand the code to a subagent with a precise scope: the files it may write, the data shape and its structure (the `principle-model-the-domain` skill), the success check. The review separation is the point, so do this even for a small feature. Follow `CODING_STANDARDS.md` and the "Where things go" table in AGENTS.md.
5. **Verify on the matching surface** (the `principle-prove-it-works` skill): `cargo xtask snap` and a look at `target/snaps/*.png` for anything a user can see, `cargo run -p eclipse -- --tree target/tree.json --scene <scene>` for labels and roles, a test against the fixture replies for a new command or record, and a read back from a real keyboard after a write. "Inconclusive" is not a pass.
6. **Order the commits.** Small units that each build and pass, scaffold before feature (the `principle-sequence-verifiable-units` skill).
7. **Challenge a contested design.** When the shape was a close call, run the `code-review` skill on the branch before opening the pull request.
8. **Land it**: commit to `master` with the `babysit-git` skill, or open a pull request with the `file-pr` skill when the owner asks for one. A user-facing feature also updates `docs/user/eclipse.md`.

## When you are a delegate

An orchestrator gave you this work with a brief (the `playbook-orchestrate` skill). The brief decides the paths you own, the checkout and anything under "Decided already"; the steps here decide the rest.

- Steps 3 and 4 are the orchestrator's: the brief is the plan, and you are the delegate. Run step 2, the `architect` skill, unless the brief's "Decided already" fixes the shape; say which.
- Start no subagents. A step that hands work to a subagent is yours to do.
- When the work ends in a pull request, open it with the `file-pr` skill and link it, but leave the watch to the orchestrator.
- Report each step of this playbook as done or skipped, with the reason for each skip.

**Reply:** what you built, what you chose and why (a table when there were real alternatives), the step 3 plan, how you verified it, and the decisions still open.
