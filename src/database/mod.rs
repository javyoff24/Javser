//! SQLite database support for Javser applications.
//!
//! Values passed to parameterized queries are JSON values. Arrays and objects
//! are stored as compact JSON text; SQLite blobs are returned as byte arrays.

use rusqlite::{types::{Value as SqlValue, ValueRef}, Connection, params_from_iter};
use serde_json::{Map, Number, Value};
use std::{error::Error, fmt, path::Path};

#[derive(Debug)]
pub struct DatabaseError(String);

impl fmt::Display for DatabaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.0) }
}
impl Error for DatabaseError {}
impl From<rusqlite::Error> for DatabaseError {
    fn from(error: rusqlite::Error) -> Self { Self(error.to_string()) }
}
pub type DatabaseResult<T> = Result<T, DatabaseError>;

#[derive(Debug)]
pub struct Database {
    connection: Connection,
}

impl Database {
    /// Open or create a SQLite database file.
    pub fn open(path: impl AsRef<Path>) -> DatabaseResult<Self> {
        Ok(Self { connection: Connection::open(path)? })
    }

    /// Create an isolated in-memory SQLite database.
    pub fn in_memory() -> DatabaseResult<Self> {
        Ok(Self { connection: Connection::open_in_memory()? })
    }

    /// Set a busy timeout to avoid immediate SQLITE_BUSY failures.
    pub fn set_busy_timeout_ms(&self, milliseconds: u64) -> DatabaseResult<()> {
        self.connection.busy_timeout(std::time::Duration::from_millis(milliseconds)).map_err(Into::into)
    }

    /// Execute SQL without parameters (DDL or statements without user input).
    pub fn execute_batch(&self, sql: &str) -> DatabaseResult<()> {
        self.connection.execute_batch(sql).map_err(Into::into)
    }

    /// Execute one parameterized INSERT, UPDATE, or DELETE statement.
    /// Returns the number of rows affected.
    pub fn execute(&self, sql: &str, parameters: &[Value]) -> DatabaseResult<usize> {
        let values = parameters.iter().map(to_sql_value).collect::<Vec<_>>();
        self.connection.execute(sql, params_from_iter(values)).map_err(Into::into)
    }

    /// Execute a parameterized SELECT and return rows as JSON objects.
    pub fn query(&self, sql: &str, parameters: &[Value]) -> DatabaseResult<Vec<Value>> {
        let values = parameters.iter().map(to_sql_value).collect::<Vec<_>>();
        let mut statement = self.connection.prepare(sql)?;
        let columns = statement.column_names().iter().map(|name| (*name).to_owned()).collect::<Vec<_>>();
        let mut rows = statement.query(params_from_iter(values))?;
        let mut output = Vec::new();
        while let Some(row) = rows.next()? {
            let mut object = Map::new();
            for (index, name) in columns.iter().enumerate() {
                object.insert(name.clone(), from_sql_value(row.get_ref(index)?));
            }
            output.push(Value::Object(object));
        }
        Ok(output)
    }

    /// Run a group of SQL statements atomically. Any error rolls the transaction back.
    pub fn transaction_batch(&mut self, statements: &[&str]) -> DatabaseResult<()> {
        let transaction = self.connection.transaction()?;
        for statement in statements {
            transaction.execute_batch(statement)?;
        }
        transaction.commit().map_err(Into::into)
    }

    /// Execute a SQL script inside a transaction. Any failure rolls it back.
    pub fn transaction_sql(&mut self, sql: &str) -> DatabaseResult<()> {
        let transaction = self.connection.transaction()?;
        transaction.execute_batch(sql)?;
        transaction.commit().map_err(Into::into)
    }

    /// Return the underlying SQLite schema version.
    pub fn schema_version(&self) -> DatabaseResult<i64> {
        self.connection.query_row("PRAGMA schema_version", [], |row| row.get(0)).map_err(Into::into)
    }
}

fn to_sql_value(value: &Value) -> SqlValue {
    match value {
        Value::Null => SqlValue::Null,
        Value::Bool(value) => SqlValue::Integer(i64::from(*value)),
        Value::Number(number) => {
            if let Some(value) = number.as_i64() { SqlValue::Integer(value) }
            else if let Some(value) = number.as_u64() {
                i64::try_from(value).map(SqlValue::Integer).unwrap_or_else(|_| SqlValue::Text(value.to_string()))
            } else { SqlValue::Real(number.as_f64().unwrap_or_default()) }
        }
        Value::String(value) => SqlValue::Text(value.clone()),
        Value::Array(_) | Value::Object(_) => SqlValue::Text(value.to_string()),
    }
}

fn from_sql_value(value: ValueRef<'_>) -> Value {
    match value {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(value) => Value::Number(Number::from(value)),
        ValueRef::Real(value) => Number::from_f64(value).map(Value::Number).unwrap_or(Value::Null),
        ValueRef::Text(value) => Value::String(String::from_utf8_lossy(value).into_owned()),
        ValueRef::Blob(value) => Value::Array(value.iter().map(|byte| Value::Number(Number::from(*byte))).collect()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn database() -> Database { Database::in_memory().expect("in-memory SQLite") }

    #[test]
    fn creates_table_and_runs_parameterized_crud() {
        let db = database();
        db.execute_batch("CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL, active INTEGER NOT NULL);").unwrap();
        assert_eq!(db.execute("INSERT INTO users (name, active) VALUES (?, ?)", &[json!("Javy"), json!(true)]).unwrap(), 1);
        let rows = db.query("SELECT id, name, active FROM users WHERE name = ?", &[json!("Javy")]).unwrap();
        assert_eq!(rows, vec![json!({"id":1,"name":"Javy","active":1})]);
        assert_eq!(db.execute("UPDATE users SET active = ? WHERE id = ?", &[json!(false), json!(1)]).unwrap(), 1);
        assert_eq!(db.execute("DELETE FROM users WHERE id = ?", &[json!(1)]).unwrap(), 1);
        assert!(db.query("SELECT * FROM users", &[]).unwrap().is_empty());
    }

    #[test]
    fn parameters_keep_user_input_out_of_sql() {
        let db = database();
        db.execute_batch("CREATE TABLE notes (body TEXT);").unwrap();
        let hostile = "'); DROP TABLE notes; --";
        db.execute("INSERT INTO notes (body) VALUES (?)", &[json!(hostile)]).unwrap();
        assert_eq!(db.query("SELECT body FROM notes", &[]).unwrap(), vec![json!({"body":hostile})]);
    }

    #[test]
    #[test]
    fn serializes_json_parameters_and_blob_results() {
        let db = database();
        db.execute_batch("CREATE TABLE values_table (payload TEXT, bytes BLOB);").unwrap();
        db.execute(
            "INSERT INTO values_table (payload, bytes) VALUES (?, X'010203')",
            &[json!({"ok":true})],
        ).unwrap();
        let rows = db.query("SELECT payload, bytes FROM values_table", &[]).unwrap();
        assert_eq!(rows[0]["payload"], "{\"ok\":true}");
        assert_eq!(rows[0]["bytes"], json!([1, 2, 3]));
    }

    #[test]
    fn transaction_batch_commits_all_statements() {
        let mut db = database();
        db.transaction_batch(&[
            "CREATE TABLE items (id INTEGER PRIMARY KEY);",
            "INSERT INTO items VALUES (1);",
            "INSERT INTO items VALUES (2);",
        ]).unwrap();
        assert_eq!(db.query("SELECT id FROM items ORDER BY id", &[]).unwrap().len(), 2);
    }

    #[test]
    fn transaction_batch_rolls_back_on_error() {
        let mut db = database();
        db.execute_batch("CREATE TABLE unique_items (id INTEGER PRIMARY KEY);").unwrap();
        let result = db.transaction_batch(&[
            "INSERT INTO unique_items VALUES (1);",
            "INSERT INTO unique_items VALUES (1);",
        ]);
        assert!(result.is_err());
        assert!(db.query("SELECT id FROM unique_items", &[]).unwrap().is_empty());
    }
}
