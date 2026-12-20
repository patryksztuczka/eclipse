# Eclipse

A desktop panel for Dark Project keyboards, verified on the Onionite V2, written in Rust with [Rune](https://github.com/anomalyco/rune). It replaces the vendor's web panel: remap any key on both layers of each of the three Profiles, set the lighting, try every key in a live test, and give each computer its own Profile, so the same keyboard types Polish letters on a Mac and on Windows without Karabiner.

![The Keys tab](docs/user/keys.png)

## Quickstart

```sh
cargo run -p eclipse            # open the panel; plug the keyboard in with its cable
cargo xtask setup                # once per clone: Git hooks
cargo xtask verify               # what CI runs
cargo xtask snap                 # pictures of every screen in target/snaps/, no keyboard needed
cargo xtask bundle               # macOS: target/bundle/Eclipse.app, for Open at login
cargo xtask release              # macOS: signed, notarized Eclipse-<version>.dmg (docs/operations/release.md)
```

How to use it is in [docs/user/eclipse.md](docs/user/eclipse.md). How the repository works is in [AGENTS.md](AGENTS.md) and [docs/](docs/README.md).

## Layout

| Path | What |
| --- | --- |
| `crates/eclipse-protocol` | the keyboard's wire format: Requests, Replies, Keymaps, Actions, Lighting; pure and tested against recorded replies |
| `crates/eclipse-hid` | finds the keyboard and exchanges feature reports over hidapi |
| `apps/eclipse` | the Rune app: window, menu bar icon, background worker |
| `xtask` | `cargo xtask verify`, `snap`, `setup`, `bundle`, `release` |

## Status

Built and checked on macOS against firmware 20.28: reading, the Keys, Lighting and Profiles tabs, the live test and the menu bar icon. Writes go through the same path as the verified no-op write, but were not exercised on the keyboard while it was unattended. Windows builds in CI and has not been run on a machine. Other keyboards of the family are recognised and read, but not written to until someone checks them ([Keyboard ADR 0003](docs/internals/keyboard/adr/0003-write-only-to-models-someone-has-checked.md)).

## Origin

Started on 2026-12-20 from [boberstack](https://github.com/patryksztuczka/boberstack) at commit `c264a06`, then moved from TypeScript to Rust. Kept: the agent instructions and skills, the comment rule (root ADR 0004), Conventional Commits, the hook that blocks `--no-verify`, and the PR title check. Cut: the Effect api, the web, desktop, mobile and CLI apps, Postgres, Alchemy deploys, Vite+ and every TypeScript lint, together with the skills that only served them (`effect-best-practices`, `verify-web`, `verify-mobile`).
