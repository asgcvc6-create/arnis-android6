//! Android: where the app's files live.
//!
//! A phone has no home folder, no Desktop and no `%APPDATA%`, and the process may not write to
//! the usual temp directory. Everything in Arnis that asks the `dirs` crate or `env::temp_dir()`
//! is pointed at the app's own folders here, once, before any thread starts. Worlds go to a
//! public folder when the app may write there, else to the app's own storage.

// Compiled on every platform (it is plain std), used only on Android.
#![allow(dead_code)]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Used only when the process name cannot be read (it is the package id in tauri.conf.json).
const FALLBACK_PACKAGE: &str = "app.arnis.mobile";

/// The Android package name: an app process is named after its package.
fn package_name() -> String {
    fs::read("/proc/self/cmdline")
        .ok()
        .and_then(|raw| {
            let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
            String::from_utf8(raw[..end].to_vec()).ok()
        })
        // A secondary process is "package:name".
        .map(|name| name.split(':').next().unwrap_or("").to_string())
        .filter(|name| name.contains('.') && !name.contains('/') && !name.contains(' '))
        .unwrap_or_else(|| FALLBACK_PACKAGE.to_string())
}

/// The app's private folder, which only it can read.
fn private_dir() -> PathBuf {
    PathBuf::from("/data/data").join(package_name())
}

/// The app's folder on shared storage: no permission is needed to write there.
fn app_external_dir() -> PathBuf {
    PathBuf::from("/storage/emulated/0/Android/data")
        .join(package_name())
        .join("files")
}

/// Whether a file can be created in `dir` (it is made first if missing).
fn writable(dir: &Path) -> bool {
    if fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".arnis-write-test");
    let ok = fs::write(&probe, b"").is_ok();
    let _ = fs::remove_file(&probe);
    ok
}

/// Points HOME, TMPDIR and the XDG folders at the app's own storage. Call first thing in the
/// entry point: it changes the environment, which no other thread may be reading yet.
pub fn init() {
    let private = private_dir();
    let files = private.join("files");
    let cache = private.join("cache");
    for dir in [&files, &cache, &files.join("data"), &files.join("config")] {
        let _ = fs::create_dir_all(dir);
    }
    unsafe {
        env::set_var("HOME", &files);
        env::set_var("TMPDIR", &cache);
        env::set_var("XDG_CACHE_HOME", &cache);
        env::set_var("XDG_DATA_HOME", files.join("data"));
        env::set_var("XDG_CONFIG_HOME", files.join("config"));
    }
}

/// The public folder worlds are saved to when the app may write there: Download/Arnis, which
/// every file manager shows and Minecraft can import from.
fn public_dir() -> PathBuf {
    PathBuf::from("/storage/emulated/0/Download/Arnis")
}

/// Where new worlds and .mcworld files go: Download/Arnis once the app has been given access to
/// shared storage ("All files access"), else the app's own folder on shared storage, else its
/// private one. Looked at on every call, because the access can be granted while Arnis runs.
pub fn output_root() -> PathBuf {
    [
        public_dir(),
        app_external_dir().join("Arnis"),
        private_dir().join("files").join("Arnis"),
    ]
    .into_iter()
    .find(|dir| writable(dir))
    .unwrap_or_else(|| private_dir().join("files"))
}

/// Whether `path` lies in one of the app's own folders, which file managers cannot open on
/// Android 11 and later, although a public folder could be used now.
pub fn is_app_private_path(path: &Path) -> bool {
    path.starts_with(private_dir())
        || path.starts_with(
            app_external_dir()
                .parent()
                .unwrap_or(Path::new("/"))
                .to_path_buf(),
        )
}

/// A saved path in the app's own storage is replaced by the public folder once that is writable,
/// so a path saved before the permission was granted does not keep the worlds out of reach.
pub fn upgrade_saved_path(saved: &Path) -> Option<PathBuf> {
    if is_app_private_path(saved) && writable(&public_dir()) {
        Some(public_dir())
    } else {
        None
    }
}

/// The saves folder of a Java launcher for Android (PojavLauncher, Zalith) when one is installed
/// and visible, else the output folder. Java Edition does not run on a phone by itself.
pub fn java_saves_dir() -> PathBuf {
    [
        "/storage/emulated/0/games/PojavLauncher/.minecraft/saves",
        "/storage/emulated/0/games/PojavLauncher/saves",
        "/storage/emulated/0/games/ZalithLauncher/.minecraft/saves",
    ]
    .iter()
    .map(PathBuf::from)
    .find(|dir| dir.is_dir() && writable(dir))
    .unwrap_or_else(output_root)
}
