use crate::{data_structures::JavserValue, error_handling::{JavserError, JavserResult}};
fn text_arg<'a>(name: &str, args: &'a [JavserValue], index: usize) -> JavserResult<&'a str> {
    match args.get(index) {
        Some(JavserValue::String(value)) => Ok(value),
        Some(value) => Err(JavserError::type_error(format!("{name}() argument {} must be string, found {}", index + 1, value.type_name()))),
        None => Err(JavserError::runtime(format!("{name}() missing argument {}", index + 1))),
    }
}
fn convert(value: toml::Value) -> JavserValue {
    match value {
        toml::Value::String(v) => JavserValue::String(v),
        toml::Value::Integer(v) => JavserValue::Int(v),
        toml::Value::Float(v) => JavserValue::Float(v),
        toml::Value::Boolean(v) => JavserValue::Bool(v),
        toml::Value::Datetime(v) => JavserValue::String(v.to_string()),
        other => JavserValue::String(other.to_string()),
    }
}
pub fn call(name: &str, args: Vec<JavserValue>) -> JavserResult<JavserValue> {
    use JavserValue::*;
    match name {
        "config.load" => {
            if args.len()>2 { return Err(JavserError::runtime("config.load() expects 0..=2 arguments")); }
            let path=if args.is_empty() { "javser.toml" } else { text_arg(name,&args,0)? };
            let profile=if args.len()==2 { Some(text_arg(name,&args,1)?) } else { None };
            crate::config::load_global(path,profile).map_err(JavserError::runtime)?;
            Ok(Null)
        }
        "config.get" => {
            if args.is_empty() || args.len()>2 { return Err(JavserError::runtime("config.get() expects 1..=2 arguments")); }
            let key=text_arg(name,&args,0)?;
            match crate::config::global_get(key).map_err(JavserError::runtime)? {
                Some(value) => Ok(convert(value)),
                None if args.len()==2 => Ok(args[1].clone()),
                None => Err(JavserError::runtime(format!("Missing configuration key '{key}'"))),
            }
        }
        "config.has" => {
            if args.len()!=1 { return Err(JavserError::runtime("config.has() expects 1 argument")); }
            Ok(Bool(crate::config::global_has(text_arg(name,&args,0)?).map_err(JavserError::runtime)?))
        }
        "config.profile" => {
            if !args.is_empty() { return Err(JavserError::runtime("config.profile() expects no arguments")); }
            Ok(crate::config::global_profile().map_err(JavserError::runtime)?.map(String).unwrap_or(Null))
        }
        _ => Err(JavserError::runtime(format!("Unknown configuration function '{name}'"))),
    }
}
