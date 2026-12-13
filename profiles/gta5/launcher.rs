//! VodkaGTA5 launcher: finds launch-main.cmd and starts it hidden.
//! Search order: beside this exe, profiles\gta5\ beside this exe, then the
//! cnf-test workspace on this machine. `--print-path` writes the resolved
//! script path to launch-path.txt beside the exe and exits (smoke test).

#![windows_subsystem = "windows"]

use std::path::PathBuf;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn candidate_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            dirs.push(dir.to_path_buf());
            dirs.push(dir.join("profiles").join("gta5"));
        }
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        dirs.push(
            PathBuf::from(profile)
                .join("AppData\\Local\\Temp\\opencode\\cnf-test"),
        );
    }
    dirs
}

fn find_script() -> Option<PathBuf> {
    for dir in candidate_dirs() {
        let script = dir.join("launch-main.cmd");
        if script.is_file() {
            return Some(script);
        }
    }
    None
}

fn main() {
    let Some(script) = find_script() else {
        return;
    };
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--print-path") {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                let _ = std::fs::write(dir.join("launch-path.txt"), script.to_string_lossy().as_bytes());
            }
        }
        return;
    }
    let workdir = script.parent().map(|p| p.to_path_buf());
    let mut cmd = Command::new("cmd.exe");
    cmd.arg("/c").arg(&script);
    if let Some(dir) = workdir {
        cmd.current_dir(dir);
    }
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let _ = cmd.spawn();
}
