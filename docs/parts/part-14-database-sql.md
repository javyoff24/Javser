# Part 14 — Database and SQL Integration

Part 14 adds SQLite support to Javser through the public Rust library API and two CLI commands. SQLite is bundled through the Rust dependency, so users do not need to install a separate database server.

## Rust API

Open a file database or an in-memory database:

```rust
use javser::database::Database;
use serde_json::json;

let db = Database::open("app.sqlite")?;
// let db = Database::in_memory()?;

db.execute_batch(
    "CREATE TABLE IF NOT EXISTS users (
        id INTEGER PRIMARY KEY,
        name TEXT NOT NULL,
        active INTEGER NOT NULL
    );"
)?;

db.execute(
    "INSERT INTO users (name, active) VALUES (?, ?)",
    &[json!("Javy"), json!(true)],
)?;

let users = db.query(
    "SELECT id, name, active FROM users WHERE active = ?",
    &[json!(true)],
)?;
println!("{}", serde_json::to_string_pretty(&users)?);

db.execute(
    "UPDATE users SET active = ? WHERE id = ?",
    &[json!(false), json!(1)],
)?;
db.execute("DELETE FROM users WHERE id = ?", &[json!(1)])?;
```

## Parameter types

The API accepts serde_json::Value parameters:
- null maps to SQL NULL.
- Booleans map to integer 0 or 1.
- Integer and floating-point JSON numbers map to SQLite numeric values.
- Strings map to TEXT.
- JSON arrays and objects are stored as compact JSON TEXT.

Always use ? placeholders for user-supplied values. Do not concatenate untrusted input into SQL strings. Query results are returned as JSON objects keyed by column name; SQLite BLOB values become arrays of byte numbers.

## Transactions

Use transaction_batch(&mut self, &[&str]) for a group of SQL statements that must succeed or fail together. The transaction commits only when every statement succeeds; otherwise it rolls back.

## CLI

Run a SQL query and print rows as JSON:

```sh
cargo run -- db-query app.sqlite "SELECT id, name FROM users"
```

Execute a statement:

```sh
cargo run -- db-exec app.sqlite "CREATE TABLE IF NOT EXISTS users (id INTEGER PRIMARY KEY, name TEXT NOT NULL)"
cargo run -- db-exec app.sqlite "INSERT INTO users (name) VALUES ('Javy')"
```

The CLI currently accepts raw SQL without bind parameters. For dynamic values, use the Rust API's parameterized execute and query methods.

## Tests

```sh
cargo test --lib database
cargo test --all-targets
cargo build --release
```

## Current boundaries

This milestone provides a real SQLite library API and SQL CLI. It does not yet add database statements to Javser's .jvs grammar or direct AST interpreter. Connection pooling, async queries, ORM/model generation, migrations framework, PostgreSQL/MySQL drivers, and dynamic query parameter binding in the CLI are future work.
