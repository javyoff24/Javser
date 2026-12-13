//! Secure self-update support using GitHub Releases.
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{env, fs, path::{Path, PathBuf}, process::Command, time::Duration};
const RELEASE_API: &str = "https://api.github.com/repos/javyoff24/Javser/releases/latest";
#[derive(Debug, Deserialize)]
struct Release { tag_name: String, assets: Vec<Asset> }
#[derive(Debug, Deserialize)]
struct Asset { name: String, browser_download_url: String }
fn client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder().user_agent(concat!("Javser/", env!("CARGO_PKG_VERSION"))).timeout(Duration::from_secs(180)).build().map_err(|e| format!("Could not create update client: {e}"))
}
fn latest_release() -> Result<Release, String> {
    client()?.get(RELEASE_API).send().map_err(|e| format!("Could not contact GitHub Releases: {e}"))?.error_for_status().map_err(|e| format!("GitHub Releases returned an error: {e}"))?.json::<Release>().map_err(|e| format!("Invalid release metadata: {e}"))
}
fn platform_asset() -> Result<&'static str, String> {
    if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        Ok("javser-windows-x64.exe")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Ok("javser-linux-x64")
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        Ok("javser-macos-x64")
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Ok("javser-macos-arm64")
    } else {
        Err(format!("Self-updates are not yet available for this platform ({}-{}).", env::consts::OS, env::consts::ARCH))
    }
}
fn parse_version(tag: &str) -> Result<Version, String> { Version::parse(tag.trim_start_matches('v')).map_err(|e| format!("Invalid release version '{tag}': {e}")) }
fn download(url: &str) -> Result<Vec<u8>, String> {
    if !url.starts_with("https://github.com/") && !url.starts_with("https://objects.githubusercontent.com/") { return Err("Refusing update download from an untrusted URL".into()); }
    client()?.get(url).send().map_err(|e| format!("Download failed: {e}"))?.error_for_status().map_err(|e| format!("Download failed: {e}"))?.bytes().map(|b| b.to_vec()).map_err(|e| format!("Could not read downloaded file: {e}"))
}
fn asset_url<'a>(release: &'a Release, name: &str) -> Result<&'a str, String> {
    release.assets.iter().find(|a| a.name == name).map(|a| a.browser_download_url.as_str()).ok_or_else(|| format!("Release {} does not contain {name}", release.tag_name))
}
fn current_executable() -> Result<PathBuf, String> { env::current_exe().map_err(|e| format!("Could not locate Javser executable: {e}")) }
fn install_windows(executable: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = executable.parent().ok_or("Executable has no parent directory")?;
    let temp = parent.join(format!(".javser-update-{}.exe", std::process::id()));
    fs::write(&temp, bytes).map_err(|e| format!("Could not stage update: {e}"))?;
    let script = parent.join(format!(".javser-update-{}.ps1", std::process::id()));
    let quote = |p: &Path| p.to_string_lossy().replace('\'', "''");
    let body = format!("$ErrorActionPreference = 'Stop'\n$pidToWait = {}\n$source = '{}'\n$target = '{}'\nwhile (Get-Process -Id $pidToWait -ErrorAction SilentlyContinue) {{ Start-Sleep -Milliseconds 300 }}\nfor ($i = 0; $i -lt 30; $i++) {{ try {{ Move-Item -LiteralPath $source -Destination $target -Force; break }} catch {{ Start-Sleep -Milliseconds 500 }} }}\nif (Test-Path -LiteralPath $source) {{ throw 'Could not replace Javser executable.' }}\nRemove-Item -LiteralPath $PSCommandPath -Force -ErrorAction SilentlyContinue\n", std::process::id(), quote(&temp), quote(executable));
    fs::write(&script, body).map_err(|e| format!("Could not prepare update helper: {e}"))?;
    Command::new("powershell.exe").args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-File"]).arg(&script).spawn().map_err(|e| { let _ = fs::remove_file(&temp); let _ = fs::remove_file(&script); format!("Could not start the update helper: {e}") })?;
    Ok(())
}
#[cfg(not(target_os = "windows"))]
fn install_unix(executable: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let parent = executable.parent().ok_or("Executable has no parent directory")?;
    let temp = parent.join(format!(".javser-update-{}.tmp", std::process::id()));
    fs::write(&temp, bytes).map_err(|e| format!("Could not stage update: {e}"))?;
    let mut permissions = fs::metadata(executable).map_err(|e| e.to_string())?.permissions();
    permissions.set_mode(permissions.mode() | 0o111);
    fs::set_permissions(&temp, permissions).map_err(|e| e.to_string())?;
    fs::rename(&temp, executable).map_err(|e| { let _ = fs::remove_file(&temp); format!("Could not replace Javser executable: {e}") })
}
/// Check the latest stable release. When apply is true, download, verify and stage it.
pub fn update(apply: bool, quiet: bool) -> Result<(), String> {
    let release = latest_release()?;
    let latest = parse_version(&release.tag_name)?;
    let current = Version::parse(env!("CARGO_PKG_VERSION")).map_err(|e| e.to_string())?;
    if latest <= current { if !quiet { crate::terminal::success(format!("Javser is up to date (v{current}).")); } return Ok(()); }
    if !quiet { crate::terminal::info(format!("Update available: v{current} -> v{latest}.")); }
    if !apply { if !quiet { crate::terminal::info("Run javser update --yes to install it."); } return Ok(()); }
    let name = platform_asset()?;
    let bytes = download(asset_url(&release, name)?)?;
    let checksum_text = String::from_utf8(download(asset_url(&release, &format!("{name}.sha256"))?)?).map_err(|_| "Release checksum is not valid UTF-8")?;
    let expected = checksum_text.split_whitespace().next().unwrap_or("");
    let actual = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect::<String>();
    if expected.len() != 64 || !actual.eq_ignore_ascii_case(expected) { return Err("Update checksum verification failed; the installed program was not changed.".into()); }
    let executable = current_executable()?;
    #[cfg(target_os = "windows")]
    install_windows(&executable, &bytes)?;
    #[cfg(not(target_os = "windows"))]
    install_unix(&executable, &bytes)?;
    if !quiet {
        crate::terminal::success(format!("Javser v{latest} downloaded and verified."));
        #[cfg(target_os = "windows")]
        crate::terminal::info("The updater will replace javser.exe after this process exits. Open a new terminal afterwards.");
        #[cfg(not(target_os = "windows"))]
        crate::terminal::info("Restart the terminal command to use the new version.");
    }
    Ok(())
}
