# Release

A release is a signed, notarized and stapled `Eclipse-<version>.dmg` with one universal binary for Apple silicon and Intel Macs, attached to a GitHub Release with its SHA-256. Windows builds are not released yet.

## Cutting a release

1. Set `version` in `[workspace.package]` of `Cargo.toml`, run `cargo xtask verify`, and commit to `master`. Wait for CI to pass on that commit.
2. Tag it and push the tag:

   ```sh
   git tag -a v0.1.0 -m "Eclipse 0.1.0"
   git push origin v0.1.0
   ```

3. `.github/workflows/release.yml` runs on the tag. It refuses a tag that does not match the workspace version, runs `cargo xtask release` on a macOS runner and creates the GitHub Release with generated notes. Notarization usually takes minutes, but the account's first submission took 71, so the job allows 150. Edit the notes on GitHub afterwards if they need more than the commit list.

A failed run leaves no release. Fix the cause, delete the tag (`git push origin :v0.1.0` and `git tag -d v0.1.0`), tag the fixed commit and push again.

## What `cargo xtask release` does

It builds `eclipse` for `aarch64-apple-darwin` and `x86_64-apple-darwin`, joins them with `lipo`, packs `target/bundle/Eclipse.app` as `cargo xtask bundle` does and signs it with the hardened runtime and a secure timestamp. Then it makes `target/bundle/Eclipse-<version>.dmg` with a link to `/Applications`, signs it, sends it to Apple's notary service and waits, staples the ticket, checks it with `spctl` and writes `Eclipse-<version>.dmg.sha256`.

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
cargo xtask release
```

`gh release create v0.1.0 target/bundle/Eclipse-0.1.0.dmg target/bundle/Eclipse-0.1.0.dmg.sha256 --generate-notes` then publishes what it built.
