# Release

A release is a signed, notarized and stapled `Eclipse-<version>.dmg` with one universal binary for Apple silicon and Intel Macs, attached to a GitHub Release with its SHA-256. Next to it go `Eclipse-<version>.zip`, the same app for the in-app updater, and `latest.json`, the signed manifest the updater reads ([root ADR 0005](../internals/system/adr/0005-update-in-place-from-signed-github-releases.md)). For Linux on x86_64 there are `eclipse-panel_<version>_amd64.deb`, `eclipse-panel-<version>-1-x86_64.pkg.tar.zst` for Arch and `eclipse-panel-<version>-linux-x86_64.tar.gz`, each with its SHA-256. Windows builds are not released yet.

## Cutting a release

1. Set `version` in `[workspace.package]` of `Cargo.toml`, run `cargo xtask verify`, and commit to `master`. Wait for CI to pass on that commit.
2. Tag it and push the tag:

   ```sh
   git tag -a v0.1.0 -m "Eclipse 0.1.0"
   git push origin v0.1.0
   ```

3. `.github/workflows/release.yml` runs on the tag. It refuses a tag that does not match the workspace version, runs `cargo xtask release` on a macOS runner and `cargo xtask bundle` on an Ubuntu one, and creates the GitHub Release with generated notes when both succeed. Notarization usually takes minutes, but the account's first submission took 71, so the job allows 150. Edit the notes on GitHub afterwards if they need more than the commit list.

The release stays a draft until every file is uploaded, so the updater never finds a `latest.json` whose zip is missing.

A failed run leaves no release. Fix the cause, delete the tag (`git push origin :v0.1.0` and `git tag -d v0.1.0`), tag the fixed commit and push again. Never do that to a release that was published: installed apps remember the hash each version had and refuse a rebuilt one, so a fix to a published release ships as the next version.

## The Linux packages

The Linux job builds on Ubuntu 22.04, so the program runs on glibc 2.35 or later. `packaging/arch/package.sh` packs the same program for Arch in an Arch container. The job installs both packages and checks that each opens its window before the release goes out. The job has no signing secrets.

Linux has no counterpart to notarization. The publish job signs a GitHub attestation instead, which ties each package to this repository, the workflow and the commit:

```sh
gh attestation verify eclipse-panel_0.2.0_amd64.deb --repo patryksztuczka/eclipse
```

The Linux app does not update itself. A user installs the next package by hand.

## What `cargo xtask release` does

It builds `eclipse` for `aarch64-apple-darwin` and `x86_64-apple-darwin`, joins them with `lipo`, packs `target/bundle/Eclipse.app` as `cargo xtask bundle` does and signs it with the hardened runtime and a secure timestamp. It zips the app, notarizes the zip, staples the ticket to the app and zips it again as `target/bundle/Eclipse-<version>.zip`. Then it makes `target/bundle/Eclipse-<version>.dmg` with a link to `/Applications`, signs it, sends it to Apple's notary service and waits, staples the ticket, checks it with `spctl` and writes `Eclipse-<version>.dmg.sha256`. Last, it writes `target/bundle/latest.json`, which lists the zip for both Mac architectures and the disk image for installs the app cannot replace, each entry signed with the update key.

The version must be `MAJOR.MINOR.PATCH` with minor and patch below 1000, and each release must have a higher version than the last: the manifest's sequence comes from it and installed apps refuse a lower one.

The app needs no entitlements: reading and writing the keyboard over IOKit HID works under the hardened runtime.

It signs with the only "Developer ID Application" certificate in the keychain, or the one `ECLIPSE_SIGN_IDENTITY` names (a name or a SHA-1 from `security find-identity -v -p codesigning`). It notarizes with the App Store Connect API key in `ECLIPSE_NOTARY_KEY` (the `.p8` path), `ECLIPSE_NOTARY_KEY_ID` and `ECLIPSE_NOTARY_ISSUER` when all three are set, and otherwise with the `notarytool` keychain profile in `ECLIPSE_NOTARY_PROFILE`, `eclipse-notary` by default.

When Apple rejects the image, the error prints the `xcrun notarytool log` command that shows the reasons.

## Credentials, once

Everything here needs a paid Apple Developer Program membership. Only the Account Holder can create a Developer ID certificate.

### The Developer ID certificate

In Xcode: Settings → Accounts → the Apple ID → Manage Certificates → + → Developer ID Application. The certificate and its private key land in the login keychain. `security find-identity -v -p codesigning` lists it as `Developer ID Application: <name> (<team id>)`.

For CI, export it: in Keychain Access, under My Certificates, right-click the certificate → Export → `.p12`, with a password.

### The App Store Connect API key

App Store Connect → Users and Access → Integrations → App Store Connect API → Team Keys → +, with the Developer role. Download the `AuthKey_<key id>.p8` file (Apple offers it once) and note the Key ID and the Issuer ID shown above the list.

### The update key

The updater trusts manifests signed with one Ed25519 key; its public half is `apps/eclipse/update-key.pub`, which the app builds in and `cargo xtask release` compares with the secret before it builds anything. The owner's copy of the secret half is in `~/.config/eclipse-release/update-key.hex` on the Mac that made it; keep another copy in a password manager. Losing it means every installed Eclipse ignores later releases until the user installs one by hand.

`cargo xtask release` reads the key, as 64 hex digits, from `ECLIPSE_UPDATE_KEY`. To make a new one (only when replacing a lost or leaked key; it also rewrites `apps/eclipse/update-key.pub`):

```sh
cargo xtask update-key ~/.config/eclipse-release/update-key.hex
gh secret set ECLIPSE_UPDATE_KEY < ~/.config/eclipse-release/update-key.hex
```

### GitHub secrets

```sh
base64 -i DeveloperID.p12 | gh secret set MACOS_CERTIFICATE_P12
gh secret set MACOS_CERTIFICATE_PASSWORD
gh secret set NOTARY_KEY_P8 < AuthKey_XXXXXXXXXX.p8
gh secret set NOTARY_KEY_ID
gh secret set NOTARY_ISSUER_ID
```

`gh secret set` without input asks for the value, so it does not stay in the shell history. Delete the `.p12` and the `.p8` from the disk afterwards, or keep them in a password manager.

### Releasing from this Mac instead of CI

With the certificate in the login keychain, store the notary credentials once and run the task:

```sh
xcrun notarytool store-credentials eclipse-notary --key AuthKey_XXXXXXXXXX.p8 --key-id XXXXXXXXXX --issuer <issuer id>
rustup target add x86_64-apple-darwin
ECLIPSE_UPDATE_KEY="$(cat ~/.config/eclipse-release/update-key.hex)" cargo xtask release
```

`gh release create v0.1.0 target/bundle/Eclipse-0.1.0.dmg target/bundle/Eclipse-0.1.0.dmg.sha256 target/bundle/Eclipse-0.1.0.zip target/bundle/latest.json --generate-notes` then publishes what it built.
