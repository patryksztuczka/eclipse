# Context map

## Contexts

- [Keyboard](./docs/internals/keyboard/GLOSSARY.md): owns everything a Dark Project keyboard of the common family stores and how to read and write it: Profiles, Layers, Keymaps, Actions and Profile settings. The app's own settings (Roles, Auto switch, the login item) use its words but live on the computer, not the keyboard.

There is one context. A second one would earn its place with words of its own, such as macros or another keyboard model.

## Where each context's documents live

| Context | Docs | Code | ADRs cited as |
| --- | --- | --- | --- |
| Keyboard | [docs/internals/keyboard](./docs/internals/keyboard) | `crates/eclipse-protocol`, `crates/eclipse-hid`, `apps/eclipse` | Keyboard ADR |
| none (system-wide) | [docs/internals/system](./docs/internals/system) | `xtask`, `.github` | root ADR |
