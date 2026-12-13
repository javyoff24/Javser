//! JSON helpers layered over Javser's canonical value serializer.
use crate::data_structures::{from_json, to_json, to_json_pretty, JavserValue};
pub fn parse(source: &str) -> Result<JavserValue, String> { from_json(source) }
pub fn stringify(value: &JavserValue) -> Result<String, String> { to_json(value) }
pub fn stringify_pretty(value: &JavserValue) -> Result<String, String> { to_json_pretty(value) }
pub fn is_valid(source: &str) -> bool { serde_json::from_str::<serde_json::Value>(source).is_ok() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn round_trips_json_values() {
        let value = parse(r#"{"ok":true,"count":3}"#).unwrap();
        assert_eq!(parse(&stringify(&value).unwrap()).unwrap(), value);
        assert!(is_valid("[1,2]")); assert!(!is_valid("[1,]"));
    }
}
