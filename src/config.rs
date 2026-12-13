//! Layered TOML, dotenv, profile, and environment configuration.
use std::{collections::BTreeMap, env, fs, path::{Path, PathBuf}, sync::{OnceLock, RwLock}};
use toml::Value;

#[derive(Debug, Clone)]
pub struct Config { values: BTreeMap<String, Value>, profile: String, source: PathBuf }

impl Config {
    pub fn load(path: impl AsRef<Path>, profile: Option<&str>) -> Result<Self, String> {
        let path = path.as_ref();
        let raw = fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let doc: Value = toml::from_str(&raw).map_err(|e| format!("invalid TOML: {e}"))?;
        let table = doc.as_table().ok_or("configuration root must be a table")?;
        let selected = profile.map(str::to_owned).or_else(|| env::var("APP_ENV").ok())
            .or_else(|| env::var("JAVSER_ENV").ok()).unwrap_or_else(|| "development".into());
        validate_key(&selected)?;
        let mut values = BTreeMap::new();
        for (key, value) in table { if key != "profiles" { flatten(key, value, &mut values); } }
        if let Some(profiles) = table.get("profiles") {
            let profiles = profiles.as_table().ok_or("'profiles' must be a table")?;
            if let Some(overlay) = profiles.get(&selected) {
                let overlay = overlay.as_table().ok_or("selected profile must be a table")?;
                for (key, value) in overlay { flatten(key, value, &mut values); }
            }
        }
        let dotenv = read_dotenv(&path.parent().unwrap_or(Path::new(".")).join(".env"))?;
        for key in values.keys().cloned().collect::<Vec<_>>() {
            let env_key = key.to_ascii_uppercase().replace('.', "_");
            let dotenv_value = dotenv.get(&env_key).cloned()
                .or_else(|| dotenv.get(&format!("JAVSER_{env_key}")).cloned());
            if let Some(value) = dotenv_value {
                values.insert(key.clone(), Value::String(value));
            }
            if let Ok(value) = env::var(&env_key).or_else(|_| env::var(format!("JAVSER_{env_key}"))) {
                values.insert(key, Value::String(value));
            }
        }
        for (key, value) in &dotenv {
            if let Some(key) = key.strip_prefix("JAVSER_") {
                values.entry(key.to_ascii_lowercase().replace('_', ".")).or_insert_with(|| Value::String(value.clone()));
            }
        }
        Ok(Self { values, profile: selected, source: path.to_path_buf() })
    }
    pub fn get(&self, key: &str) -> Option<&Value> { self.values.get(key) }
    pub fn has(&self, key: &str) -> bool { self.values.contains_key(key) }
    pub fn profile(&self) -> &str { &self.profile }
    pub fn source(&self) -> &Path { &self.source }
    pub fn keys(&self) -> impl Iterator<Item = &String> { self.values.keys() }
}
fn validate_key(key: &str) -> Result<(), String> {
    if key.is_empty() || key.len() > 128 || !key.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')) {
        return Err(format!("invalid configuration key '{key}'"));
    }
    Ok(())
}
fn flatten(prefix: &str, value: &Value, output: &mut BTreeMap<String, Value>) {
    if let Some(table) = value.as_table() {
        for (key, child) in table { flatten(&format!("{prefix}.{key}"), child, output); }
    } else { output.insert(prefix.into(), value.clone()); }
}
fn read_dotenv(path: &Path) -> Result<BTreeMap<String, String>, String> {
    let raw = match fs::read_to_string(path) {
        Ok(value) => value,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(error) => return Err(format!("cannot read .env: {error}")),
    };
    let mut result = BTreeMap::new();
    for (index, raw_line) in raw.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        let line = line.strip_prefix("export ").unwrap_or(line);
        let (key, raw_value) = line.split_once('=').ok_or_else(|| format!("invalid .env line {}", index + 1))?;
        let key = key.trim();
        validate_key(key).map_err(|error| format!(".env line {}: {error}", index + 1))?;
        let value = raw_value.trim();
        let value = if value.len() >= 2 && ((value.starts_with('"') && value.ends_with('"')) || (value.starts_with('\'') && value.ends_with('\''))) {
            &value[1..value.len()-1]
        } else { value };
        result.insert(key.into(), value.into());
    }
    Ok(result)
}
static GLOBAL: OnceLock<RwLock<Option<Config>>> = OnceLock::new();
fn global() -> &'static RwLock<Option<Config>> { GLOBAL.get_or_init(|| RwLock::new(None)) }
pub fn load_global(path: impl AsRef<Path>, profile: Option<&str>) -> Result<(), String> {
    *global().write().map_err(|_| "configuration lock poisoned")? = Some(Config::load(path, profile)?);
    Ok(())
}
pub fn global_get(key: &str) -> Result<Option<Value>, String> {
    Ok(global().read().map_err(|_| "configuration lock poisoned")?.as_ref().and_then(|c| c.get(key)).cloned())
}
pub fn global_has(key: &str) -> Result<bool, String> {
    Ok(global().read().map_err(|_| "configuration lock poisoned")?.as_ref().is_some_and(|c| c.has(key)))
}
pub fn global_profile() -> Result<Option<String>, String> {
    Ok(global().read().map_err(|_| "configuration lock poisoned")?.as_ref().map(|c| c.profile().to_owned()))
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    struct Temp(PathBuf);
    impl Temp { fn new() -> Self { let id=NEXT.fetch_add(1,Ordering::Relaxed); let p=env::temp_dir().join(format!("javser-config-{}-{id}",std::process::id())); fs::create_dir_all(&p).unwrap(); Self(p) } }
    impl Drop for Temp { fn drop(&mut self) { let _=fs::remove_dir_all(&self.0); } }
    #[test] fn reads_nested_toml_and_default_profile() {
        let d=Temp::new(); fs::write(d.0.join("javser.toml"), "[app]\nname='Javser'\n[server]\nport=3000\n").unwrap();
        let c=Config::load(d.0.join("javser.toml"),Some("development")).unwrap();
        assert_eq!(c.get("app.name").unwrap().as_str(),Some("Javser")); assert_eq!(c.get("server.port").unwrap().as_integer(),Some(3000));
    }
    #[test] fn profile_overrides_base() {
        let d=Temp::new(); fs::write(d.0.join("javser.toml"), "[server]\nport=3000\n[profiles.production.server]\nport=8080\n").unwrap();
        let c=Config::load(d.0.join("javser.toml"),Some("production")).unwrap(); assert_eq!(c.get("server.port").unwrap().as_integer(),Some(8080));
    }
    #[test] fn dotenv_overrides_toml() {
        let d=Temp::new(); fs::write(d.0.join("javser.toml"), "[server]\nport=3000\n").unwrap(); fs::write(d.0.join(".env"), "SERVER_PORT=4567\n").unwrap();
        let c=Config::load(d.0.join("javser.toml"),Some("test")).unwrap(); assert_eq!(c.get("server.port").unwrap().as_str(),Some("4567"));
    }
    #[test] fn rejects_malformed_dotenv() {
        let d=Temp::new(); fs::write(d.0.join("javser.toml"), "[app]\nname='ok'\n").unwrap(); fs::write(d.0.join(".env"), "BAD_LINE\n").unwrap();
        assert!(Config::load(d.0.join("javser.toml"),Some("test")).unwrap_err().contains(".env line 1"));
    }
    #[test] fn missing_key_is_safe() {
        let d=Temp::new(); fs::write(d.0.join("javser.toml"), "[app]\nname='ok'\n").unwrap();
        let c=Config::load(d.0.join("javser.toml"),Some("test")).unwrap(); assert!(!c.has("missing")); assert!(c.get("missing").is_none());
    }
}
