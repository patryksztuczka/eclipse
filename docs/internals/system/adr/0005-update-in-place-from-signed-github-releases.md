# Update in place from signed GitHub Releases

**Status:** accepted, 2026-12-21.

Eclipse runs in the menu bar for weeks at a time, so a fix that only reaches people who download a new disk image by hand reaches almost nobody. The app needs to find a new version, fetch it and replace itself, as Sparkle does for native Mac apps. Sparkle is an Objective-C framework that the bundle would have to embed and call through FFI, which the workspace's `unsafe_code = "forbid"` rules out.

We use Rune's own updater, `rune-update`, pinned to the same revision as Rune. The app reads `latest.json` from the newest GitHub Release, downloads `Eclipse-<version>.zip`, and installs it only when four checks pass: the manifest's Ed25519 signature matches the public key built into the app, the archive matches the manifest's SHA-256, the new bundle is signed by our Developer ID team (`6AH2X3Z6Q4`), and Gatekeeper reports it as notarized. A helper started from the new bundle then swaps it into place and opens it. `cargo xtask release` signs `latest.json` with the secret key in `ECLIPSE_UPDATE_KEY`.

## Consequences

- Losing the update key strands every installed copy: those apps refuse a manifest signed with any other key. The secret lives outside the repository and in the `ECLIPSE_UPDATE_KEY` secret, and the owner keeps a copy in a password manager. The public half is `apps/eclipse/update-key.pub`, and the release refuses a secret that does not match it.
- A published version is never rebuilt: installed apps remember each version's hash and refuse a different one.
- The GitHub repository must be readable without signing in, because the app downloads `latest.json` and the zip anonymously.
- Each manifest carries a sequence derived from the version (`major·10⁶ + minor·10³ + patch`), and the app rejects a lower sequence, so a later release must always have a higher version.
- An app the user cannot write to, such as a standard account's copy in `/Applications` or one opened from the disk image, offers the disk image to download instead of updating in place.
- Versions before 0.1.2 have no updater; their users install 0.1.2 by hand once.

## Considered options

- Sparkle: needs `unsafe` FFI and an embedded framework.
- Only check the GitHub API and link to the release page: the user still installs by hand, which is the problem.
