use std::path::Path;

use rune_update::packaging::manifest::{
    Ed25519Keypair, ManifestBuildInput, TargetArtifactInput, build_and_sign_manifest, generate_keypair,
    sha256_reader,
};
use rune_update::zeroize::Zeroizing;

pub const KEY_ENV: &str = "ECLIPSE_UPDATE_KEY";

pub const PUBLIC_KEY_FILE: &str = "apps/eclipse/update-key.pub";

const APP: &str = "eclipse";
const ARTIFACT: &str = "desktop";
const CHANNEL: &str = "stable";

const ARCHIVE_TARGETS: [&str; 2] = ["darwin-aarch64", "darwin-x86_64"];
const IMAGE_TARGETS: [&str; 2] = ["macos-arm64-dmg", "macos-x64-dmg"];

pub fn new_key(root: &Path, out: &Path) -> Result<(), String> {
    let pair = generate_keypair().map_err(|e| e.to_string())?;
    write_secret(out, &hex(pair.secret_key()))?;
    let public = root.join(PUBLIC_KEY_FILE);
    std::fs::write(&public, pair.public_key).map_err(|e| format!("{}: {e}", public.display()))?;
    eprintln!(
        "xtask: the secret key is in {}; keep it, a lost key cannot sign updates for apps already installed",
        out.display()
    );
    eprintln!(
        "xtask: put it in GitHub with: gh secret set {KEY_ENV} < {}",
        out.display()
    );
    eprintln!(
        "xtask: the public key is in {}; commit it with the release that starts using the new key",
        public.display()
    );
    Ok(())
}

#[cfg(unix)]
fn write_secret(out: &Path, secret: &str) -> Result<(), String> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(out)
        .map_err(|e| format!("{}: {e}", out.display()))?;
    file.write_all(secret.as_bytes())
        .map_err(|e| format!("{}: {e}", out.display()))
}

#[cfg(not(unix))]
fn write_secret(out: &Path, _: &str) -> Result<(), String> {
    Err(format!(
        "{}: make the update key on a Mac, where the file can be kept private",
        out.display()
    ))
}

pub fn signing_key(root: &Path) -> Result<Ed25519Keypair, String> {
    let value = std::env::var(KEY_ENV).map_err(|_| {
        format!("{KEY_ENV} is not set; docs/operations/release.md says where the update key lives")
    })?;
    let bytes = unhex(value.trim()).ok_or_else(|| format!("{KEY_ENV} is not 64 hex digits"))?;
    let pair = Ed25519Keypair::from_secret(Zeroizing::new(bytes));
    let public = root.join(PUBLIC_KEY_FILE);
    let trusted = std::fs::read(&public).map_err(|e| format!("{}: {e}", public.display()))?;
    if trusted != pair.public_key {
        return Err(format!(
            "{KEY_ENV} does not match {PUBLIC_KEY_FILE}; installed apps would refuse this release"
        ));
    }
    Ok(pair)
}

pub fn sequence(version: &str) -> Option<u64> {
    let mut parts = version.split('.').map(|p| p.parse::<u64>().ok());
    let (major, minor, patch) = (parts.next()??, parts.next()??, parts.next()??);
    if parts.next().is_some() || minor >= 1000 || patch >= 1000 {
        return None;
    }
    Some(major * 1_000_000 + minor * 1_000 + patch)
}

pub struct Asset<'a> {
    pub path: &'a Path,
    pub url: String,
}

pub fn manifest(
    version: &str,
    archive: &Asset<'_>,
    image: &Asset<'_>,
    key: &Ed25519Keypair,
) -> Result<String, String> {
    let sequence = sequence(version).ok_or_else(|| format!("version {version} is not MAJOR.MINOR.PATCH"))?;
    let mut targets = Vec::new();
    for (keys, asset) in [(ARCHIVE_TARGETS, archive), (IMAGE_TARGETS, image)] {
        let mut file =
            std::fs::File::open(asset.path).map_err(|e| format!("{}: {e}", asset.path.display()))?;
        let (size, checksum) = sha256_reader(&mut file).map_err(|e| e.to_string())?;
        for target_key in keys {
            targets.push(TargetArtifactInput {
                target_key: target_key.to_owned(),
                url: asset.url.clone(),
                size,
                checksum,
                patches: Vec::new(),
            });
        }
    }
    let input = ManifestBuildInput {
        app: APP.to_owned(),
        artifact: ARTIFACT.to_owned(),
        channel: CHANNEL.to_owned(),
        sequence,
        version: version.to_owned(),
        rollout_percent: 100,
        required: false,
        notes: None,
        targets,
    };
    build_and_sign_manifest(&input, Some(key.secret_key())).map_err(|e| e.to_string())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64 || !text.is_ascii() {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_later_version_always_gets_a_larger_sequence() {
        assert_eq!(sequence("0.1.2"), Some(1_002));
        assert!(sequence("0.2.0") > sequence("0.1.999"));
        assert!(sequence("1.0.0") > sequence("0.999.999"));
        assert_eq!(sequence("0.1"), None);
        assert_eq!(sequence("0.1.2-beta"), None);
        assert_eq!(sequence("0.1.1000"), None);
    }

    #[test]
    fn a_key_survives_the_trip_through_hex() {
        let bytes: [u8; 32] = std::array::from_fn(|i| (i * 7) as u8);
        assert_eq!(unhex(&hex(&bytes)), Some(bytes));
        assert_eq!(unhex("zz"), None);
    }

    #[test]
    fn the_manifest_signs_both_architectures_of_the_archive_and_the_image() {
        let dir = std::env::temp_dir().join(format!("eclipse-manifest-{}", std::process::id()));
        std::fs::create_dir_all(&dir).ok();
        let (zip, dmg) = (dir.join("Eclipse.zip"), dir.join("Eclipse.dmg"));
        std::fs::write(&zip, b"zip").ok();
        std::fs::write(&dmg, b"dmg").ok();
        let key = Ed25519Keypair::from_secret(Zeroizing::new([7u8; 32]));
        let json = manifest(
            "0.1.2",
            &Asset {
                path: &zip,
                url: "https://example.com/Eclipse.zip".into(),
            },
            &Asset {
                path: &dmg,
                url: "https://example.com/Eclipse.dmg".into(),
            },
            &key,
        );
        std::fs::remove_dir_all(&dir).ok();
        let json = json.unwrap_or_default();
        for target in ARCHIVE_TARGETS.iter().chain(IMAGE_TARGETS.iter()) {
            assert!(
                json.contains(&format!("\"{target}\"")),
                "{target} missing from {json}"
            );
        }
        assert_eq!(json.matches("\"signature\"").count(), 4);
        assert!(json.contains("\"sequence\": 1002"));
    }
}
