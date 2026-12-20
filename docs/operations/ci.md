# CI

`.github/workflows/ci.yml` runs `cargo xtask verify` on macOS and on Windows for every pull request and every push to `master`: format, the comment check, clippy with warnings as errors, and the tests. Both jobs run to the end even when one fails, so a platform-specific break shows on its own.

The `CI OK` job fails when either job failed or was cancelled, so a branch rule can require that one job instead of each platform.

`.github/workflows/pr-title.yml` checks that a pull request title is a Conventional Commit subject.

CI has no keyboard: everything it tests runs against the recorded replies.
