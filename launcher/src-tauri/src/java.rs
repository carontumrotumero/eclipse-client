use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::models::JavaInstallation;

/// Finds `java` on PATH plus a few well-known install locations per OS.
/// Good enough for "deteccion automatica de Java" (spec section 10); a user
/// can still point an instance at a specific path manually.
pub fn detect_java_installations() -> Vec<JavaInstallation> {
    let mut found: Vec<PathBuf> = which::which_all("java")
        .map(|iter| iter.collect())
        .unwrap_or_default();

    for candidate in well_known_java_dirs() {
        if candidate.exists() && !found.contains(&candidate) {
            found.push(candidate);
        }
    }

    found
        .into_iter()
        .map(|path| {
            let version = read_java_version(&path);
            JavaInstallation { path: path.display().to_string(), version }
        })
        .collect()
}

#[cfg(target_os = "macos")]
fn well_known_java_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(entries) = std::fs::read_dir("/Library/Java/JavaVirtualMachines") {
        for entry in entries.flatten() {
            dirs.push(entry.path().join("Contents/Home/bin/java"));
        }
    }
    dirs
}

#[cfg(target_os = "windows")]
fn well_known_java_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    for base in ["C:\\Program Files\\Java", "C:\\Program Files\\Eclipse Adoptium"] {
        if let Ok(entries) = std::fs::read_dir(base) {
            for entry in entries.flatten() {
                dirs.push(entry.path().join("bin\\java.exe"));
            }
        }
    }
    dirs
}

#[cfg(target_os = "linux")]
fn well_known_java_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    for base in ["/usr/lib/jvm"] {
        if let Ok(entries) = std::fs::read_dir(base) {
            for entry in entries.flatten() {
                dirs.push(entry.path().join("bin/java"));
            }
        }
    }
    dirs
}

fn read_java_version(path: &PathBuf) -> Option<String> {
    let output = Command::new(path).arg("-version").output().ok()?;
    // `java -version` writes to stderr.
    let text = String::from_utf8_lossy(&output.stderr);
    text.lines().next().map(|l| l.to_string())
}

pub struct LaunchOptions<'a> {
    pub java_path: &'a str,
    pub working_dir: &'a std::path::Path,
    pub memory_mb: u32,
    pub main_class: &'a str,
    pub classpath: &'a str,
    pub jvm_args: &'a [String],
    pub game_args: &'a [String],
}

/// Spawns the Minecraft process detached from the launcher, so closing
/// Eclipse Client does not kill the running game.
pub fn launch_instance(opts: LaunchOptions) -> Result<u32, String> {
    let mut cmd = Command::new(opts.java_path);
    cmd.current_dir(opts.working_dir)
        .arg(format!("-Xmx{}M", opts.memory_mb))
        .arg(format!("-Xms{}M", opts.memory_mb.min(2048)))
        .args(opts.jvm_args)
        .arg("-cp")
        .arg(opts.classpath)
        .arg(opts.main_class)
        .args(opts.game_args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let child = cmd.spawn().map_err(|e| format!("no se pudo iniciar Java: {e}"))?;
    Ok(child.id())
}
