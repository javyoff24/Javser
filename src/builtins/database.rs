//! Source-level SQLite database built-ins.
use crate::{
    data_structures::{JavserArray, JavserObject, JavserValue},
    database::Database,
    error_handling::{JavserError, JavserResult},
};
use serde_json::{Map, Number, Value};
use std::{collections::HashMap, sync::{atomic::{AtomicI64, Ordering}, Mutex, OnceLock}};

static NEXT_DATABASE_ID: AtomicI64 = AtomicI64::new(1);
static DATABASES: OnceLock<Mutex<HashMap<i64, Database>>> = OnceLock::new();

fn databases() -> &'static Mutex<HashMap<i64, Database>> {
    DATABASES.get_or_init(|| Mutex::new(HashMap::new()))
}
fn runtime_error(message: impl Into<String>) -> JavserError { JavserError::runtime(message) }
fn string_arg<'a>(name: &str, args: &'a [JavserValue], index: usize) -> JavserResult<&'a str> {
    match args.get(index) {
        Some(JavserValue::String(value)) => Ok(value),
        Some(value) => Err(JavserError::type_error(format!("{name}() argument {} must be string, found {}", index + 1, value.type_name()))),
        None => Err(runtime_error(format!("{name}() is missing argument {}", index + 1))),
    }
}
fn handle_arg(name: &str, args: &[JavserValue]) -> JavserResult<i64> {
    match args.first() {
        Some(JavserValue::Int(id)) if *id > 0 => Ok(*id),
        Some(value) => Err(JavserError::type_error(format!("{name}() database handle must be int, found {}", value.type_name()))),
        None => Err(runtime_error(format!("{name}() is missing database handle"))),
    }
}
fn to_json(value: &JavserValue) -> Value {
    match value {
        JavserValue::Null => Value::Null,
        JavserValue::Bool(value) => Value::Bool(*value),
        JavserValue::Int(value) => Value::Number(Number::from(*value)),
        JavserValue::Float(value) => Number::from_f64(*value).map(Value::Number).unwrap_or(Value::Null),
        JavserValue::String(value) => Value::String(value.clone()),
        JavserValue::Array(value) => Value::Array(value.items().iter().map(to_json).collect()),
        JavserValue::List(value) => Value::Array(value.items().iter().map(to_json).collect()),
        JavserValue::Object(value) => Value::Object(value.fields().iter().map(|(k,v)|(k.clone(),to_json(v))).collect::<Map<_,_>>()),
        JavserValue::Map(value) => Value::Object(value.entries().iter().map(|(k,v)|(k.clone(),to_json(v))).collect::<Map<_,_>>()),
    }
}
fn from_json(value: Value) -> JavserValue {
    match value {
        Value::Null => JavserValue::Null,
        Value::Bool(value) => JavserValue::Bool(value),
        Value::Number(value) => value.as_i64().map(JavserValue::Int).unwrap_or_else(|| JavserValue::Float(value.as_f64().unwrap_or_default())),
        Value::String(value) => JavserValue::String(value),
        Value::Array(values) => JavserValue::Array(JavserArray::new(values.into_iter().map(from_json).collect())),
        Value::Object(values) => {
            let mut object = JavserObject::new();
            for (key, value) in values { object.set(key, from_json(value)); }
            JavserValue::Object(object)
        }
    }
}
fn sql_parameters(args: &[JavserValue]) -> Vec<Value> { args.iter().map(to_json).collect() }

pub(super) fn call(name: &str, args: Vec<JavserValue>) -> JavserResult<JavserValue> {
    use JavserValue::*;
    match name {
        "database.open" | "database.memory" => {
            let database = if name == "database.open" {
                if args.len() != 1 { return Err(runtime_error("database.open() expects a file path")); }
                Database::open(string_arg(name, &args, 0)?)
            } else {
                if !args.is_empty() { return Err(runtime_error("database.memory() expects no arguments")); }
                Database::in_memory()
            }.map_err(|error| runtime_error(error.to_string()))?;
            let id = NEXT_DATABASE_ID.fetch_add(1, Ordering::Relaxed);
            if id <= 0 { return Err(runtime_error("Database handle limit exceeded")); }
            databases().lock().map_err(|_| runtime_error("Database registry is unavailable"))?.insert(id, database);
            Ok(Int(id))
        }
        "database.close" => {
            if args.len() != 1 { return Err(runtime_error("database.close() expects a database handle")); }
            let id = handle_arg(name, &args)?;
            let removed = databases().lock().map_err(|_| runtime_error("Database registry is unavailable"))?.remove(&id);
            if removed.is_none() { return Err(runtime_error(format!("Unknown or closed database handle {id}"))); }
            Ok(Null)
        }
        "database.execute" | "database.query" => {
            if args.len() < 2 { return Err(runtime_error(format!("{name}() expects handle, SQL, and optional parameters"))); }
            let id = handle_arg(name, &args)?;
            let sql = string_arg(name, &args, 1)?;
            let parameters = sql_parameters(&args[2..]);
            let registry = databases().lock().map_err(|_| runtime_error("Database registry is unavailable"))?;
            let database = registry.get(&id).ok_or_else(|| runtime_error(format!("Unknown or closed database handle {id}")))?;
            if name == "database.execute" {
                let affected = database.execute(sql, &parameters).map_err(|error| runtime_error(error.to_string()))?;
                Ok(Int(affected as i64))
            } else {
                let rows = database.query(sql, &parameters).map_err(|error| runtime_error(error.to_string()))?;
                Ok(Array(JavserArray::new(rows.into_iter().map(from_json).collect())))
            }
        }
        "database.batch" | "database.transaction" => {
            if args.len() != 2 { return Err(runtime_error(format!("{name}() expects handle and SQL script"))); }
            let id = handle_arg(name, &args)?;
            let sql = string_arg(name, &args, 1)?;
            let mut registry = databases().lock().map_err(|_| runtime_error("Database registry is unavailable"))?;
            let database = registry.get_mut(&id).ok_or_else(|| runtime_error(format!("Unknown or closed database handle {id}")))?;
            if name == "database.batch" {
                database.execute_batch(sql).map_err(|error| runtime_error(error.to_string()))?;
            } else {
                database.transaction_sql(sql).map_err(|error| runtime_error(error.to_string()))?;
            }
            Ok(Null)
        }
        "database.schema_version" => {
            if args.len() != 1 { return Err(runtime_error("database.schema_version() expects a database handle")); }
            let id = handle_arg(name, &args)?;
            let registry = databases().lock().map_err(|_| runtime_error("Database registry is unavailable"))?;
            let database = registry.get(&id).ok_or_else(|| runtime_error(format!("Unknown or closed database handle {id}")))?;
            Ok(Int(database.schema_version().map_err(|error| runtime_error(error.to_string()))?))
        }
        _ => Err(JavserError::with_kind(crate::error_handling::ErrorKind::Name, format!("Unknown database function '{name}'"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use JavserValue::*;

    #[test]
    fn opens_executes_queries_and_closes_in_memory_database() {
        let handle = call("database.memory", vec![]).unwrap();
        let id = handle.clone();
        call("database.batch", vec![handle.clone(), String("CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT);".into())]).unwrap();
        assert_eq!(call("database.execute", vec![handle.clone(), String("INSERT INTO users (name) VALUES (?)".into()), String("Javy".into())]).unwrap(), Int(1));
        let rows = call("database.query", vec![handle.clone(), String("SELECT id, name FROM users WHERE name = ?".into()), String("Javy".into())]).unwrap();
        let Array(rows) = rows else { panic!("expected row array"); };
        let Object(user) = rows.get(0).unwrap() else { panic!("expected row object"); };
        assert_eq!(user.get("name"), Some(&String("Javy".into())));
        assert!(matches!(call("database.schema_version", vec![handle.clone()]), Ok(Int(_))));
        call("database.close", vec![handle]).unwrap();
        assert!(call("database.schema_version", vec![id]).is_err());
    }

    #[test]
    fn transaction_rolls_back_all_statements_on_error() {
        let handle = call("database.memory", vec![]).unwrap();
        call("database.batch", vec![handle.clone(), String("CREATE TABLE items (id INTEGER PRIMARY KEY);".into())]).unwrap();
        let result = call("database.transaction", vec![handle.clone(), String("INSERT INTO items VALUES (1); INSERT INTO items VALUES (1);".into())]);
        assert!(result.is_err());
        let rows = call("database.query", vec![handle.clone(), String("SELECT id FROM items".into())]).unwrap();
        assert_eq!(rows, Array(JavserArray::default()));
        call("database.close", vec![handle]).unwrap();
    }
}
