//! Project package management for Javser.
//!
//! Registry protocol: GET {registry}/{name}/{version}.json (or latest.json)
//! returns {"version":"1.2.3","download":"https://.../package.jvs","sha256":"<hex>"}.
//! The downloaded artifact is a single Javser source file.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};
use semver::Version;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LockedPackage {
    pub version: String,
    pub source: String,
    pub checksum: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LockFile {
    pub lock_version: u32,
    pub packages: BTreeMap<String, LockedPackage>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
struct RegistryRelease {
    version: String,
    download: String,
    sha256: String,
}

fn err(message: impl Into<String>) -> String { message.into() }
fn manifest_path(root: &Path) -> PathBuf { root.join("javser.toml") }
fn lock_path(root: &Path) -> PathBuf { root.join("javser.lock") }
fn read_manifest(root: &Path) -> Result<toml::Value, String> {
    let path = manifest_path(root);
    let raw = fs::read_to_string(&path).map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
    toml::from_str(&raw).map_err(|e| format!("Invalid javser.toml: {e}"))
}
fn write_manifest(root: &Path, manifest: &toml::Value) -> Result<(), String> {
    let raw = toml::to_string_pretty(manifest).map_err(|e| e.to_string())?;
    fs::write(manifest_path(root), raw).map_err(|e| e.to_string())
}
fn read_lock(root: &Path) -> Result<LockFile, String> {
    let path = lock_path(root);
    if !path.exists() { return Ok(LockFile { lock_version: 1, packages: BTreeMap::new() }); }
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| format!("Invalid javser.lock: {e}"))
}
fn write_lock(root: &Path, lock: &LockFile) -> Result<(), String> {
    let raw = serde_json::to_string_pretty(lock).map_err(|e| e.to_string())?;
    fs::write(lock_path(root), format!("{raw}\n")).map_err(|e| e.to_string())
}
fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}
fn checksum(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}
fn dependencies_mut(manifest: &mut toml::Value) -> Result<&mut toml::map::Map<String, toml::Value>, String> {
    if manifest.get("dependencies").is_none() {
        manifest.as_table_mut().ok_or("Manifest root must be a table")?
            .insert("dependencies".into(), toml::Value::Table(toml::map::Map::new()));
    }
    manifest.get_mut("dependencies").and_then(toml::Value::as_table_mut)
        .ok_or_else(|| "[dependencies] must be a table".into())
}
fn registry(manifest: &toml::Value) -> Result<String, String> {
    manifest.get("registries").and_then(|v| v.get("default")).and_then(toml::Value::as_str)
        .map(|s| s.trim_end_matches('/').to_owned())
        .filter(|s| s.starts_with("https://"))
        .ok_or_else(|| "Set [registries] default = \"https://your-registry.example\" in javser.toml first".into())
}
fn fetch_release(base: &str, name: &str, version: &str) -> Result<RegistryRelease, String> {
    let url = format!("{base}/{name}/{version}.json");
    let response = reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(30))
        .build().map_err(|e| e.to_string())?.get(&url).send().map_err(|e| format!("Registry request failed: {e}"))?
        .error_for_status().map_err(|e| format!("Registry returned an error: {e}"))?;
    response.json().map_err(|e| format!("Invalid registry metadata: {e}"))
}
fn install_release(root: &Path, name: &str, release: RegistryRelease) -> Result<(), String> {
    let version = Version::parse(&release.version).map_err(|e| format!("Invalid package version: {e}"))?;
    if release.download.starts_with("http://") || !release.download.starts_with("https://") {
        return Err("Package downloads must use HTTPS".into());
    }
    let bytes = reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(60))
        .build().map_err(|e| e.to_string())?.get(&release.download).send().map_err(|e| e.to_string())?
        .error_for_status().map_err(|e| e.to_string())?.bytes().map_err(|e| e.to_string())?;
    let actual = checksum(&bytes);
    if !actual.eq_ignore_ascii_case(&release.sha256) { return Err(format!("Checksum mismatch for {name}@{version}")); }
    let source = std::str::from_utf8(&bytes).map_err(|_| "Package source is not valid UTF-8")?;
    if source.trim().is_empty() { return Err("Package source is empty".into()); }
    let destination = root.join("packages").join(name).join(version.to_string());
    fs::create_dir_all(&destination).map_err(|e| e.to_string())?;
    fs::write(destination.join("lib.jvs"), source).map_err(|e| e.to_string())?;
    let mut manifest = read_manifest(root)?;
    dependencies_mut(&mut manifest)?.insert(name.into(), toml::Value::String(format!("={version}")));
    write_manifest(root, &manifest)?;
    let mut lock = read_lock(root)?;
    lock.lock_version = 1;
    lock.packages.insert(name.into(), LockedPackage {
        version: version.to_string(), source: release.download, checksum: actual,
    });
    write_lock(root, &lock)
}

pub fn init_project(root: impl AsRef<Path>, name: &str) -> Result<(), String> {
    let root = root.as_ref();
    if !valid_name(name) { return Err("Project name may contain only letters, digits, '_' and '-'".into()); }
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let path = manifest_path(root);
    if path.exists() { return Err("javser.toml already exists".into()); }
    let manifest = format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n\n");
    fs::write(path, manifest).map_err(|e| e.to_string())?;
    write_lock(root, &LockFile { lock_version: 1, packages: BTreeMap::new() })?;
    fs::create_dir_all(root.join("src")).map_err(|e| e.to_string())?;
    if !root.join("src/main.jvs").exists() {
        fs::write(root.join("src/main.jvs"), "fn main() {\n    output(\"Hello from Javser!\")\n}\n").map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn install_local(root: impl AsRef<Path>, name: &str, source_path: impl AsRef<Path>) -> Result<(), String> {
    let root = root.as_ref();
    if !valid_name(name) { return Err("Invalid package name".into()); }
    let source_path = source_path.as_ref();
    let file = if source_path.is_dir() { source_path.join("lib.jvs") } else { source_path.to_path_buf() };
    let bytes = fs::read(&file).map_err(|e| format!("Cannot read package {}: {e}", file.display()))?;
    let source = std::str::from_utf8(&bytes).map_err(|_| "Package source must be UTF-8")?;
    if source.trim().is_empty() { return Err("Package source is empty".into()); }
    let version = "0.0.0-local";
    let destination = root.join("packages").join(name).join(version);
    fs::create_dir_all(&destination).map_err(|e| e.to_string())?;
    fs::write(destination.join("lib.jvs"), source).map_err(|e| e.to_string())?;
    let mut manifest = read_manifest(root)?;
    let mut local_dependency = toml::map::Map::new();
    local_dependency.insert("path".into(), toml::Value::String(source_path.display().to_string()));
    dependencies_mut(&mut manifest)?.insert(name.into(), toml::Value::Table(local_dependency));
    write_manifest(root, &manifest)?;
    let mut lock = read_lock(root)?;
    lock.packages.insert(name.into(), LockedPackage {
        version: version.into(), source: format!("path:{}", file.display()), checksum: checksum(&bytes),
    });
    write_lock(root, &lock)
}

pub fn install_registry(root: impl AsRef<Path>, spec: &str) -> Result<(), String> {
    let (name, version) = spec.split_once('@').ok_or("Use package@version")?;
    if !valid_name(name) { return Err("Invalid package name".into()); }
    let root = root.as_ref();
    let base = registry(&read_manifest(root)?)?;
    let release = fetch_release(&base, name, version)?;
    install_release(root, name, release)
}

pub fn remove(root: impl AsRef<Path>, name: &str) -> Result<(), String> {
    let root = root.as_ref();
    let mut manifest = read_manifest(root)?;
    if dependencies_mut(&mut manifest)?.remove(name).is_none() { return Err(format!("Dependency '{name}' is not declared")); }
    write_manifest(root, &manifest)?;
    let mut lock = read_lock(root)?;
    lock.packages.remove(name);
    write_lock(root, &lock)?;
    let package_dir = root.join("packages").join(name);
    if package_dir.exists() { fs::remove_dir_all(package_dir).map_err(|e| e.to_string())?; }
    Ok(())
}

pub fn update(root: impl AsRef<Path>) -> Result<usize, String> {
    let root = root.as_ref();
    let manifest = read_manifest(root)?;
    let base = registry(&manifest)?;
    let lock = read_lock(root)?;
    let mut changed = 0;
    for (name, current) in lock.packages {
        if current.source.starts_with("path:") { continue; }
        let release = fetch_release(&base, &name, "latest")?;
        if Version::parse(&release.version).map_err(|e| e.to_string())? > Version::parse(&current.version).map_err(|e| e.to_string())? {
            install_release(root, &name, release)?;
            changed += 1;
        }
    }
    Ok(changed)
}

pub fn list(root: impl AsRef<Path>) -> Result<LockFile, String> { read_lock(root.as_ref()) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn creates_manifest_and_lockfile() {
        let dir = std::env::temp_dir().join(format!("javser-pm-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        init_project(&dir, "sample_app").unwrap();
        assert!(dir.join("javser.toml").exists());
        assert!(dir.join("javser.lock").exists());
        assert!(dir.join("src/main.jvs").exists());
        let _ = fs::remove_dir_all(dir);
    }
    #[test]
    fn rejects_invalid_project_names() {
        assert!(init_project(std::env::temp_dir().join("javser-invalid"), "../bad").is_err());
    }
}
