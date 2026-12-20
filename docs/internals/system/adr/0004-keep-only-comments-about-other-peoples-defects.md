# Keep only comments about other people's defects

**Status:** accepted, 2026-10-30 in the boberstack template; enforcement rewritten for Rust on 2026-12-20.

Code in this repository carries no prose comments. A comment stays only when it records a defect or quirk in software we do not own, such as the keyboard's firmware, an operating system, hidapi, Rune or a build tool, and the code that works around it. Such a comment starts with `VENDOR:`. Everything else a comment would say has a home listed in [docs/README.md](../../../README.md#where-a-sentence-belongs): a name, a type or a test, or the glossary, ADR, module file or commit message it belongs to.

A vendor workaround is the one reason that belongs at the line. The code looks wrong without it, the next reader would "fix" it, and the reason stops being true when the vendor ships a fix. Any other reason outlives the line, and a copy beside the code drifts from the place that holds the original. Agents also copy comments into new code, which spreads a workaround along with its excuse. A rule that allows "useful" comments cannot be checked: no linter can tell a useful comment from narration.

## What stays

- `VENDOR:` comments. One may run over several lines; the comment lines directly after it belong to it.
- `SAFETY:` comments, should the workspace ever lift its `unsafe_code = "forbid"` lint.
- Attributes such as `#[allow(...)]`, which carry their reason in a `reason = "..."` argument instead of a comment.

## Enforcement

`cargo xtask comments`, part of `cargo xtask verify`, reports every line in a `.rs` file that starts with `//` (doc comments included) unless it starts with `// VENDOR:` or `// SAFETY:`. The pre-push hook and CI run it.

## Cost

Public items lose their doc comments, so `cargo doc` and an editor's hover show a signature and no prose. A reader who needs the reason opens the glossary or the ADR. A vendor note that needs more than a few lines is a sign the workaround deserves an ADR, with the comment linking there.

## Considered options

- Allow comments for deviations, invariants and spec references: nothing can check it.
- Ban comments with an autofix: the fix deletes the reason and leaves the workaround behind.
