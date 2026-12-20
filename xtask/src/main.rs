use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const SCENES: [&str; 8] = [
    "keys",
    "fn-layer",
    "lighting",
    "per-key",
    "profiles",
    "unchecked",
    "searching",
    "unavailable",
];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = root();
    let outcome = match args.first().map(String::as_str) {
        Some("verify") => verify(&root),
        Some("comments") => comments(&root),
        Some("setup") => setup(&root),
        Some("snap") => snap(&root),
        Some("bundle") => bundle(&root),
        _ => Err("usage: cargo xtask <verify | comments | setup | snap | bundle>".to_owned()),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("xtask: {problem}");
            ExitCode::FAILURE
        }
    }
}

fn root() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest.parent().map_or(manifest.clone(), Path::to_path_buf)
}

fn cargo(root: &Path, args: &[&str]) -> Result<(), String> {
    eprintln!("xtask: cargo {}", args.join(" "));
    let status = Command::new(env!("CARGO"))
        .args(args)
        .current_dir(root)
        .status()
        .map_err(|e| format!("could not run cargo: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("cargo {} failed", args.join(" ")))
    }
}

fn verify(root: &Path) -> Result<(), String> {
    cargo(root, &["fmt", "--all", "--check"])?;
    comments(root)?;
    cargo(
        root,
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--locked",
            "--",
            "-D",
            "warnings",
        ],
    )?;
    cargo(root, &["test", "--workspace", "--locked"])
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if path.is_dir() && name != "target" && name != ".git" && name != ".repos" {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn comment_problem(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("//") && !trimmed.starts_with("// VENDOR:") && !trimmed.starts_with("// SAFETY:")
}

fn comments(root: &Path) -> Result<(), String> {
    let mut files = Vec::new();
    rust_files(root, &mut files);
    let mut problems = Vec::new();
    for file in files {
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        for (i, line) in text.lines().enumerate() {
            if comment_problem(line) {
                let shown = file.strip_prefix(root).unwrap_or(&file).display().to_string();
                problems.push(format!("{shown}:{}: {}", i + 1, line.trim()));
            }
        }
    }
    if problems.is_empty() {
        return Ok(());
    }
    Err(format!(
        "code keeps no prose comments, only `// VENDOR:` notes (docs/internals/system/adr/0004):\n{}",
        problems.join("\n")
    ))
}

fn setup(root: &Path) -> Result<(), String> {
    let hooks = root.join(".git").join("hooks");
    std::fs::create_dir_all(&hooks).map_err(|e| e.to_string())?;
    write_hook(
        &hooks.join("commit-msg"),
        "node scripts/conventional-commit.mjs \"$1\"\n",
    )?;
    write_hook(&hooks.join("pre-push"), "cargo xtask verify\n")?;
    eprintln!("xtask: installed the commit-msg and pre-push hooks");
    Ok(())
}

fn write_hook(path: &Path, body: &str) -> Result<(), String> {
    let script = format!("#!/bin/sh\nset -e\ncd \"$(git rev-parse --show-toplevel)\"\n{body}");
    std::fs::write(path, script).map_err(|e| format!("{}: {e}", path.display()))?;
    make_executable(path)
}

#[cfg(unix)]
fn make_executable(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())
}

#[cfg(not(unix))]
fn make_executable(_: &Path) -> Result<(), String> {
    Ok(())
}

fn snap(root: &Path) -> Result<(), String> {
    let out = root.join("target").join("snaps");
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    for scene in SCENES {
        let file = out.join(format!("{scene}.png"));
        let file = file.to_string_lossy();
        cargo(
            root,
            &[
                "run", "-q", "-p", "eclipse", "--", "--snap", &file, "--scene", scene,
            ],
        )?;
    }
    eprintln!("xtask: pictures in {}", out.display());
    Ok(())
}

const APP_ID: &str = "dev.eclipse-panel.app";

fn info_plist(version: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleIdentifier</key><string>{APP_ID}</string>
    <key>CFBundleName</key><string>Eclipse</string>
    <key>CFBundleDisplayName</key><string>Eclipse</string>
    <key>CFBundleExecutable</key><string>eclipse</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>{version}</string>
    <key>CFBundleVersion</key><string>{version}</string>
    <key>LSMinimumSystemVersion</key><string>13.0</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
"#
    )
}

fn agent_plist() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key><string>{APP_ID}.agent</string>
    <key>BundleProgram</key><string>Contents/MacOS/eclipse</string>
    <key>ProgramArguments</key>
    <array>
        <string>Contents/MacOS/eclipse</string>
        <string>--background</string>
    </array>
    <key>AssociatedBundleIdentifiers</key><string>{APP_ID}</string>
    <key>RunAtLoad</key><true/>
</dict>
</plist>
"#
    )
}

fn bundle(root: &Path) -> Result<(), String> {
    if !cfg!(target_os = "macos") {
        return Err("bundle builds a macOS .app; on other platforms run target/release/eclipse".to_owned());
    }
    cargo(root, &["build", "--release", "--locked", "-p", "eclipse"])?;
    let app = root.join("target").join("bundle").join("Eclipse.app");
    let contents = app.join("Contents");
    if app.exists() {
        std::fs::remove_dir_all(&app).map_err(|e| e.to_string())?;
    }
    let write = |path: PathBuf, text: String| -> Result<(), String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))
    };
    write(contents.join("Info.plist"), info_plist(env!("CARGO_PKG_VERSION")))?;
    write(
        contents
            .join("Library/LaunchAgents")
            .join(format!("{APP_ID}.agent.plist")),
        agent_plist(),
    )?;
    let binary = contents.join("MacOS").join("eclipse");
    std::fs::create_dir_all(contents.join("MacOS")).map_err(|e| e.to_string())?;
    std::fs::copy(root.join("target/release/eclipse"), &binary).map_err(|e| e.to_string())?;
    let signed = Command::new("codesign")
        .args(["--force", "--deep", "--sign", "-"])
        .arg(&app)
        .status()
        .map_err(|e| format!("could not run codesign: {e}"))?;
    if !signed.success() {
        return Err("codesign failed".to_owned());
    }
    eprintln!(
        "xtask: {} (move it to /Applications before turning on Open at login)",
        app.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_vendor_and_safety_notes_pass_the_comment_check() {
        assert!(comment_problem("    // explains the loop"));
        assert!(comment_problem("/// doc comment"));
        assert!(!comment_problem(
            "    // VENDOR: hidapi on macOS returns the report id twice"
        ));
        assert!(!comment_problem("let url = \"https://example.com\";"));
    }
}
