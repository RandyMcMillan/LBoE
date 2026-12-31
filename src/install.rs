// ── Installer: self-install the lboe binaries ──────────────────────────────────
//
// `lboe --install` copies the running binary (and its sibling enki-serve, when
// present) into a per-user directory; `lboe --uninstall` removes them. No sudo:
// install lands in ~/.local/bin on every platform (~/bin falls back if HOME is
// unset). PATH is never modified — the command prints guidance instead.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Result of planning an install: destination directory and the binaries to copy.
pub struct InstallPlan {
    pub dir: PathBuf,
    pub targets: Vec<(String, PathBuf)>,
}

/// Per-user install directory for a platform. Pure function for testability.
pub fn default_install_dir(home: Option<&Path>, os: &str) -> Option<PathBuf> {
    let _ = os; // same layout on every supported platform
    home.map(|h| h.join(".local").join("bin"))
}

/// Name of a binary with the platform executable suffix.
pub fn exe_name(base: &str) -> String {
    format!("{base}{}", std::env::consts::EXE_SUFFIX)
}

/// Plan an install from the running executable: install the binary itself and,
/// when it sits next to its sibling, the sibling too.
pub fn plan(current_exe: &Path, install_dir: PathBuf, os: &str) -> InstallPlan {
    let mut targets = Vec::new();
    let self_name = current_exe
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| exe_name("lboe"));

    let sibling_base = if self_name.starts_with("enki-serve") {
        "lboe"
    } else {
        "enki-serve"
    };
    let sibling = current_exe
        .parent()
        .map(|d| d.join(exe_name(sibling_base)))
        .filter(|p| p.exists() && p != current_exe);
    targets.push((self_name, current_exe.to_path_buf()));
    if let Some(s) = sibling {
        targets.push((exe_name(sibling_base), s));
    }
    let _ = os;
    InstallPlan {
        dir: install_dir,
        targets,
    }
}

/// Execute a plan: create the directory, copy binaries, set exec bits on Unix.
pub fn execute(plan: &InstallPlan) -> io::Result<()> {
    fs::create_dir_all(&plan.dir)?;
    for (name, source) in &plan.targets {
        let dest = plan.dir.join(name);
        fs::copy(source, &dest)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&dest, fs::Permissions::from_mode(0o755))?;
        }
        println!("installed {}", dest.display());
    }
    Ok(())
}

/// Remove previously installed binaries. The directory itself is left in place.
pub fn uninstall(dir: &Path, names: &[&str]) -> io::Result<()> {
    for name in names {
        let path = dir.join(exe_name(name));
        if path.exists() {
            fs::remove_file(&path)?;
            println!("removed {}", path.display());
        }
    }
    Ok(())
}

/// True when `dir` is reachable via the process PATH.
pub fn on_path(dir: &Path) -> bool {
    std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).any(|p| p == dir))
        .unwrap_or(false)
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
}

/// `lboe --install` entry point.
pub fn install() -> io::Result<()> {
    let current_exe = std::env::current_exe()?;
    let dir = default_install_dir(home_dir().as_deref(), std::env::consts::OS)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no HOME directory found"))?;
    let plan = plan(&current_exe, dir.clone(), std::env::consts::OS);
    execute(&plan)?;
    if !on_path(&dir) {
        println!();
        println!("note: {} is not on your PATH.", dir.display());
        println!("add it to your shell profile, e.g.:");
        println!("  export PATH=\"{}:$PATH\"", dir.display());
    }
    Ok(())
}

/// `lboe --uninstall` entry point.
pub fn uninstall_current() -> io::Result<()> {
    let dir = default_install_dir(home_dir().as_deref(), std::env::consts::OS)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no HOME directory found"))?;
    uninstall(&dir, &["lboe", "enki-serve"])
}

// ── Cuneiform font ─────────────────────────────────────────────────────────────

/// Noto Sans Cuneiform (OFL) — covers Unicode blocks U+12000–U+1254F so
/// terminals with system font fallback can render original cuneiform.
/// Hosted in this repo (assets/fonts/) so the installer and the GitHub Pages
/// site share one origin we control; the OFL license ships alongside.
pub const CUNEIFORM_FONT_URL: &str =
    "https://raw.githubusercontent.com/RandyMcMillan/LBoE/master/assets/fonts/NotoSansCuneiform-Regular.ttf";
pub const CUNEIFORM_FONT_NAME: &str = "NotoSansCuneiform-Regular.ttf";
pub const CUNEIFORM_FONT_SHA256: &str =
    "b4e0a892514fcb1beb081c8b652fb36689f77105491d1796c2c3f5a59b4524d2";

/// Per-user font directory for a platform. Pure function for testability.
pub fn font_dir(home: Option<&Path>, os: &str) -> Option<PathBuf> {
    match os {
        "macos" => home.map(|h| h.join("Library").join("Fonts")),
        "windows" => std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|l| l.join("Microsoft").join("Windows").join("Fonts")),
        _ => home.map(|h| h.join(".local").join("share").join("fonts")),
    }
}

fn sha256_hex(path: &Path) -> io::Result<String> {
    let out = if std::env::consts::OS == "windows" {
        std::process::Command::new("certutil")
            .args(["-hashfile"])
            .arg(path)
            .arg("SHA256")
            .output()?
    } else {
        std::process::Command::new("shasum")
            .args(["-a", "256"])
            .arg(path)
            .output()?
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let hex: String = text
        .chars()
        .filter(|c| c.is_ascii_hexdigit())
        .collect::<String>()
        .to_lowercase();
    if hex.len() >= 64 {
        Ok(hex[..64].to_string())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "could not compute sha256 of downloaded font",
        ))
    }
}

/// `lboe --install --with-cuneiform-font` step. Downloads via curl (TLS),
/// pins the sha256, installs per-user. No-op when already present.
pub fn install_cuneiform_font() -> io::Result<()> {
    let dir = font_dir(home_dir().as_deref(), std::env::consts::OS)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no font directory found"))?;
    let dest = dir.join(CUNEIFORM_FONT_NAME);
    if dest.exists() {
        println!("font already installed: {}", dest.display());
        return Ok(());
    }

    fs::create_dir_all(&dir)?;
    let tmp = dir.join(format!("{CUNEIFORM_FONT_NAME}.download"));
    println!("downloading {CUNEIFORM_FONT_NAME}...");
    let status = std::process::Command::new("curl")
        .args(["-sL", "--fail", "--max-time", "120", "-o"])
        .arg(&tmp)
        .arg(CUNEIFORM_FONT_URL)
        .status()?;
    if !status.success() {
        let _ = fs::remove_file(&tmp);
        return Err(io::Error::new(
            io::ErrorKind::Other,
            format!("font download failed (curl exit {status})"),
        ));
    }

    let digest = sha256_hex(&tmp)?;
    if digest != CUNEIFORM_FONT_SHA256 {
        let _ = fs::remove_file(&tmp);
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("font checksum mismatch: got {digest}"),
        ));
    }

    fs::rename(&tmp, &dest)?;
    println!("installed {}", dest.display());

    if std::env::consts::OS == "linux" {
        let _ = std::process::Command::new("fc-cache").arg("-f").status();
    }
    if std::env::consts::OS == "windows" {
        println!("note: register the font per-user to use it system-wide:");
        println!("  HKCU\\Software\\Microsoft\\Windows NT\\CurrentVersion\\Fonts");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_dir_uses_dot_local_bin_under_home() {
        let dir = default_install_dir(Some(Path::new("/home/enki")), "macos").unwrap();
        assert_eq!(dir, Path::new("/home/enki/.local/bin"));
        let dir = default_install_dir(Some(Path::new("C:\\Users\\enki")), "windows").unwrap();
        assert_eq!(dir, Path::new("C:\\Users\\enki").join(".local").join("bin"));
    }

    #[test]
    fn font_dir_is_per_user_per_platform() {
        let mac = font_dir(Some(Path::new("/Users/enki")), "macos").unwrap();
        assert_eq!(mac, Path::new("/Users/enki/Library/Fonts"));
        let linux = font_dir(Some(Path::new("/home/enki")), "linux").unwrap();
        assert_eq!(linux, Path::new("/home/enki/.local/share/fonts"));
    }

    #[test]
    fn install_dir_requires_home() {
        assert!(default_install_dir(None, "linux").is_none());
    }

    #[test]
    fn exe_name_appends_platform_suffix() {
        if std::env::consts::EXE_SUFFIX.is_empty() {
            assert_eq!(exe_name("lboe"), "lboe");
        } else {
            assert!(exe_name("lboe").ends_with(std::env::consts::EXE_SUFFIX));
        }
    }

    #[test]
    fn plan_includes_sibling_when_present() {
        let tmp = std::env::temp_dir();
        let fake = tmp.join("lboe-test-dir");
        let _ = fs::create_dir_all(&fake);
        let self_exe = fake.join(exe_name("lboe"));
        fs::write(&self_exe, b"fake").unwrap();
        let first = plan(&self_exe, tmp.clone(), "macos");
        assert_eq!(first.targets.len(), 1, "no sibling on disk → self only");

        let sibling = fake.join(exe_name("enki-serve"));
        fs::write(&sibling, b"fake").unwrap();
        let second = plan(&self_exe, tmp.clone(), "macos");
        assert_eq!(second.targets.len(), 2, "sibling present → both");
        let _ = fs::remove_dir_all(&fake);
    }
}
