# Coding standards

The rules code in this repository is written and reviewed against. Each has one home; this file only points to it.

- **Rust**: the `[workspace.lints]` table in [Cargo.toml](Cargo.toml) is the checked part: no `unsafe`, `clippy::all` denied, no `unwrap`, no `todo!`, no ignored `#[must_use]`. `rustfmt.toml` sets the format. Errors are typed enums at a crate's edge (`onionite_hid::Error`, `onionite_protocol::ReplyError`); the app reports them in the UI, not with a panic.
- **Protocol**: `onionite-protocol` stays pure: no I/O, no threads, no clocks. Bytes are decoded once, at the edge, into the glossary's types (`Action`, `Keymap`, `Lighting`), and the rest of the code never indexes a report.
- **UI**: views are functions of `State`; a click changes `State` through a method in `model.rs`, which hands keyboard work to the worker in `device.rs`. Colours come from `theme.rs`.
- **Domain language and boundaries**: the [Context Map](CONTEXT-MAP.md) and the [Keyboard glossary](docs/internals/keyboard/GLOSSARY.md). Changing the model follows the [`domain-modeling` skill](.agents/skills/domain-modeling/SKILL.md).
- **Engineering principles**: the `principle-*` skills in [`.agents/skills/`](.agents/skills), one rule each. Cite one by name in a review finding.
- **Docs**: [docs/README.md](docs/README.md#where-a-sentence-belongs) says where a sentence belongs. Prose follows the [`unslop` skill](.agents/skills/unslop/SKILL.md).
- **Comments**: code keeps only `VENDOR:` comments about defects in software we do not own ([root ADR 0004](docs/internals/system/adr/0004-keep-only-comments-about-other-peoples-defects.md)), enforced by `cargo xtask comments`.
- **Commits**: Conventional Commit subjects, checked by [`scripts/conventional-commit.mjs`](scripts/conventional-commit.mjs) in the `commit-msg` hook; the [`babysit-git`](.agents/skills/babysit-git/SKILL.md) skill.
- **Dependencies**: exact versions (`=x.y.z`) or a pinned git revision.
