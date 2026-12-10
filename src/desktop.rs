//! Self-installing XDG desktop entry, embedded icons, and floating terminal launcher.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Reverse-DNS application ID shared across `.desktop`, Ghostty, and Wayland compositors.
pub const APP_ID: &str = "io.github.resume_pipeline";

const ICON_SVG: &[u8] = include_bytes!("../assets/resume-pipeline.svg");
const ICON_256_PNG: &[u8] = include_bytes!("../assets/icon-256.png");
const ICON_128_PNG: &[u8] = include_bytes!("../assets/resume-pipeline.png");

/// Paths written when installing user XDG desktop integration.
#[derive(Debug, Clone)]
pub struct InstallPaths {
    pub desktop_file: PathBuf,
    pub svg_icon: PathBuf,
    pub png_256_icon: PathBuf,
    pub png_128_icon: PathBuf,
}

impl InstallPaths {
    fn for_data_dir(data_dir: &Path) -> Self {
        let hicolor = data_dir.join("icons/hicolor");
        Self {
            desktop_file: data_dir.join(format!("applications/{APP_ID}.desktop")),
            svg_icon: hicolor.join(format!("scalable/apps/{APP_ID}.svg")),
            png_256_icon: hicolor.join(format!("256x256/apps/{APP_ID}.png")),
            png_128_icon: hicolor.join(format!("128x128/apps/{APP_ID}.png")),
        }
    }
}

/// Returns `true` when executed from inside a mounted Linux AppImage.
pub fn is_running_as_appimage() -> bool {
    std::env::var_os("APPIMAGE").is_some_and(|v| !v.is_empty())
}

fn resolve_self_exe_from(appimage: Option<OsString>, current_exe: PathBuf) -> PathBuf {
    match appimage {
        Some(path) if !path.is_empty() => PathBuf::from(path),
        _ => current_exe,
    }
}

/// Resolves the persistent executable path, preferring `$APPIMAGE` over `/tmp/.mount_*`.
pub fn resolve_self_exe() -> io::Result<PathBuf> {
    Ok(resolve_self_exe_from(
        std::env::var_os("APPIMAGE"),
        std::env::current_exe()?,
    ))
}

/// Resolves `$XDG_DATA_HOME` or falls back to `$HOME/.local/share`.
pub fn resolve_xdg_data_dir() -> io::Result<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(dir));
    }
    if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(home).join(".local/share"));
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        "Neither XDG_DATA_HOME nor HOME is set",
    ))
}

/// Resolves a directory containing `data/` so GUI-launched instances locate YAML sources.
pub fn resolve_data_workdir(exe: &Path) -> Option<PathBuf> {
    if let Ok(cwd) = std::env::current_dir()
        && cwd.join("data").is_dir()
    {
        return Some(cwd);
    }
    if let Some(parent) = exe.parent()
        && parent.join("data").is_dir()
    {
        return Some(parent.to_path_buf());
    }
    None
}

fn format_exec_path(exe: &Path) -> String {
    let raw = exe.to_string_lossy();
    if raw.chars().any(char::is_whitespace) || raw.contains('"') {
        let escaped = raw.replace('\\', "\\\\").replace('"', "\\\"");
        format!("\"{escaped}\"")
    } else {
        raw.into_owned()
    }
}

/// Generates the `.desktop` entry contents targeting `exe --window`.
pub fn render_desktop_entry(exe: &Path, workdir: Option<&Path>) -> String {
    let exe_cmd = format_exec_path(exe);
    let path_line = workdir
        .map(|dir| format!("Path={}\n", dir.to_string_lossy()))
        .unwrap_or_default();

    format!(
        "[Desktop Entry]\n\
         Name=Resume Pipeline\n\
         Comment=Targeted YAML & Typst resume builder TUI\n\
         Exec={exe_cmd} --window\n\
         {path_line}\
         Icon={APP_ID}\n\
         Terminal=false\n\
         Type=Application\n\
         Categories=Office;Utility;\n\
         StartupWMClass={APP_ID}\n\
         StartupNotify=true\n\
         Keywords=resume;cv;typst;yaml;tui;pdf;\n"
    )
}

fn refresh_xdg_caches(data_dir: &Path) {
    let hicolor = data_dir.join("icons/hicolor");
    let apps = data_dir.join("applications");
    let _ = Command::new("gtk-update-icon-cache")
        .args(["-f", "-t"])
        .arg(&hicolor)
        .output();
    let _ = Command::new("update-desktop-database")
        .arg(&apps)
        .output();
}

fn write_asset(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, bytes)
}

/// Writes embedded icons and `.desktop` entry into the specified XDG data directory.
pub fn install_desktop_integration_to(
    data_dir: &Path,
    exe: &Path,
    workdir: Option<&Path>,
) -> io::Result<InstallPaths> {
    let paths = InstallPaths::for_data_dir(data_dir);
    write_asset(&paths.svg_icon, ICON_SVG)?;
    write_asset(&paths.png_256_icon, ICON_256_PNG)?;
    write_asset(&paths.png_128_icon, ICON_128_PNG)?;

    let desktop_contents = render_desktop_entry(exe, workdir);
    write_asset(&paths.desktop_file, desktop_contents.as_bytes())?;

    Ok(paths)
}

/// Installs embedded icons and `.desktop` entry into the user's XDG data directory and refreshes caches.
pub fn install_desktop_integration(exe: &Path) -> io::Result<InstallPaths> {
    let data_dir = resolve_xdg_data_dir()?;
    let workdir = resolve_data_workdir(exe);
    let paths = install_desktop_integration_to(&data_dir, exe, workdir.as_deref())?;
    refresh_xdg_caches(&data_dir);
    Ok(paths)
}

/// Silently installs missing XDG icons/`.desktop` integration on first `--window` launch.
pub fn ensure_desktop_integration_installed(exe: &Path) {
    if is_running_as_appimage() {
        return;
    }
    let Ok(data_dir) = resolve_xdg_data_dir() else {
        return;
    };
    let paths = InstallPaths::for_data_dir(&data_dir);
    if paths.desktop_file.is_file() && paths.svg_icon.is_file() {
        return;
    }
    let workdir = resolve_data_workdir(exe);
    if install_desktop_integration_to(&data_dir, exe, workdir.as_deref()).is_ok() {
        refresh_xdg_caches(&data_dir);
    }
}

fn remove_if_exists(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err),
    }
}

/// Removes installed XDG icons and `.desktop` entry from the specified XDG data directory.
pub fn uninstall_desktop_integration_from(data_dir: &Path) -> io::Result<()> {
    let paths = InstallPaths::for_data_dir(data_dir);
    remove_if_exists(&paths.desktop_file)?;
    remove_if_exists(&paths.svg_icon)?;
    remove_if_exists(&paths.png_256_icon)?;
    remove_if_exists(&paths.png_128_icon)?;
    Ok(())
}

/// Removes installed XDG icons and `.desktop` entry from the user's XDG data directory.
pub fn uninstall_desktop_integration() -> io::Result<()> {
    let data_dir = resolve_xdg_data_dir()?;
    uninstall_desktop_integration_from(&data_dir)?;
    refresh_xdg_caches(&data_dir);
    Ok(())
}

fn find_in_path(bin: &str) -> Option<PathBuf> {
    let candidate = Path::new(bin);
    if candidate.components().count() > 1 {
        return candidate.is_file().then(|| candidate.to_path_buf());
    }
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let full = dir.join(bin);
        if full.is_file() {
            return Some(full);
        }
    }
    None
}

fn find_terminal_binary() -> io::Result<PathBuf> {
    if let Some(term_os) = std::env::var_os("TERMINAL") {
        let term = term_os.to_string_lossy();
        let trimmed = term.trim();
        if !trimmed.is_empty()
            && let Some(found) = find_in_path(trimmed)
        {
            return Ok(found);
        }
    }

    for candidate in [
        "ghostty",
        "kitty",
        "foot",
        "alacritty",
        "wezterm",
        "xdg-terminal-exec",
        "x-terminal-emulator",
    ] {
        if let Some(found) = find_in_path(candidate) {
            return Ok(found);
        }
    }

    Err(io::Error::new(
        io::ErrorKind::NotFound,
        "No supported terminal emulator found ($TERMINAL, ghostty, kitty, foot, alacritty, wezterm)",
    ))
}

/// Builds emulator CLI args for spawning `exe` in a dedicated `112×30` floating window.
pub fn build_terminal_launch_args(
    term_bin: &str,
    exe: &Path,
    extra_args: &[OsString],
) -> Vec<OsString> {
    let base = Path::new(term_bin)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(term_bin);

    let mut args = match base {
        "ghostty" => vec![
            format!("--class={APP_ID}").into(),
            "--title=Resume Pipeline".into(),
            "--window-width=112".into(),
            "--window-height=30".into(),
            "-e".into(),
            exe.as_os_str().to_os_string(),
        ],
        "kitty" => vec![
            "--class".into(),
            APP_ID.into(),
            "--title".into(),
            "Resume Pipeline".into(),
            "-o".into(),
            "remember_window_size=no".into(),
            "-o".into(),
            "initial_window_width=112c".into(),
            "-o".into(),
            "initial_window_height=30c".into(),
            exe.as_os_str().to_os_string(),
        ],
        "foot" => vec![
            format!("--app-id={APP_ID}").into(),
            "--title=Resume Pipeline".into(),
            "-W".into(),
            "112x30".into(),
            exe.as_os_str().to_os_string(),
        ],
        "alacritty" => vec![
            "--class".into(),
            APP_ID.into(),
            "--title".into(),
            "Resume Pipeline".into(),
            "-o".into(),
            "window.dimensions.columns=112".into(),
            "-o".into(),
            "window.dimensions.lines=30".into(),
            "-e".into(),
            exe.as_os_str().to_os_string(),
        ],
        "wezterm" => vec![
            "start".into(),
            "--class".into(),
            APP_ID.into(),
            "--".into(),
            exe.as_os_str().to_os_string(),
        ],
        "xdg-terminal-exec" => vec![exe.as_os_str().to_os_string()],
        _ => vec!["-e".into(), exe.as_os_str().to_os_string()],
    };

    args.extend(extra_args.iter().cloned());
    args
}

/// Ensures desktop integration is installed and spawns `resume-pipeline` inside a floating terminal window.
pub fn launch_in_dedicated_terminal(extra_args: &[OsString]) -> io::Result<()> {
    let exe = resolve_self_exe()?;
    ensure_desktop_integration_installed(&exe);
    let term_path = find_terminal_binary()?;
    let term_str = term_path.to_string_lossy();
    let args = build_terminal_launch_args(&term_str, &exe, extra_args);
    let mut cmd = Command::new(&term_path);
    cmd.args(&args);
    if let Some(workdir) = resolve_data_workdir(&exe) {
        cmd.current_dir(workdir);
    }
    cmd.spawn()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_install_and_uninstall_desktop_integration_in_temp_dir() {
        let unique = format!(
            "resume_pipeline_desktop_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        );
        let temp_root = std::env::temp_dir().join(unique);
        let exe = Path::new("/opt/my bin/resume-pipeline");
        let workdir = Path::new("/home/user/resume-pipeline");

        let paths = install_desktop_integration_to(&temp_root, exe, Some(workdir)).unwrap();
        assert!(paths.desktop_file.is_file());
        assert!(paths.svg_icon.is_file());
        assert!(paths.png_256_icon.is_file());
        assert!(paths.png_128_icon.is_file());

        let desktop_text = fs::read_to_string(&paths.desktop_file).unwrap();
        assert!(desktop_text.contains(&format!("Icon={APP_ID}")));
        assert!(desktop_text.contains(&format!("StartupWMClass={APP_ID}")));
        assert!(desktop_text.contains("Exec=\"/opt/my bin/resume-pipeline\" --window"));
        assert!(desktop_text.contains("Path=/home/user/resume-pipeline"));

        uninstall_desktop_integration_from(&temp_root).unwrap();
        assert!(!paths.desktop_file.exists());
        assert!(!paths.svg_icon.exists());
        assert!(!paths.png_256_icon.exists());
        assert!(!paths.png_128_icon.exists());

        let _ = fs::remove_dir_all(&temp_root);
    }

    #[test]
    fn test_build_terminal_launch_args_known_terminals() {
        let exe = Path::new("/usr/bin/resume-pipeline");
        let extra = vec![OsString::from("--job"), OsString::from("Rust")];
        let to_strings = |args: Vec<OsString>| -> Vec<String> {
            args.into_iter()
                .map(|s| s.to_string_lossy().into_owned())
                .collect()
        };

        assert_eq!(
            to_strings(build_terminal_launch_args("ghostty", exe, &extra)),
            vec![
                "--class=io.github.resume_pipeline",
                "--title=Resume Pipeline",
                "--window-width=112",
                "--window-height=30",
                "-e",
                "/usr/bin/resume-pipeline",
                "--job",
                "Rust",
            ]
        );

        assert_eq!(
            to_strings(build_terminal_launch_args("alacritty", exe, &[])),
            vec![
                "--class",
                "io.github.resume_pipeline",
                "--title",
                "Resume Pipeline",
                "-o",
                "window.dimensions.columns=112",
                "-o",
                "window.dimensions.lines=30",
                "-e",
                "/usr/bin/resume-pipeline",
            ]
        );

        assert_eq!(
            to_strings(build_terminal_launch_args("foot", exe, &[])),
            vec![
                "--app-id=io.github.resume_pipeline",
                "--title=Resume Pipeline",
                "-W",
                "112x30",
                "/usr/bin/resume-pipeline",
            ]
        );
    }

    #[test]
    fn test_resolve_self_exe_prefers_appimage_env() {
        let current = PathBuf::from("/tmp/.mount_resumeXYZ/usr/bin/resume-pipeline");
        let appimage = PathBuf::from("/home/user/Applications/resume-pipeline-x86_64.AppImage");

        assert_eq!(
            resolve_self_exe_from(Some(appimage.as_os_str().to_os_string()), current.clone()),
            appimage
        );
        assert_eq!(
            resolve_self_exe_from(Some(OsString::new()), current.clone()),
            current
        );
        assert_eq!(resolve_self_exe_from(None, current.clone()), current);
    }
}
