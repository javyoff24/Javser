# Part 24 — Source-level Database

Javser source programs can now open SQLite databases and execute parameterized SQL.

## API

- `database.open(path)` — open or create a SQLite file.
- `database.memory()` — create an in-memory database.
- `database.execute(handle, sql, ...params)` — execute one parameterized INSERT, UPDATE, or DELETE statement; returns affected rows.
- `database.query(handle, sql, ...params)` — run SELECT and return an array of row objects.
- `database.batch(handle, sql)` — execute a batch of DDL or SQL statements.
- `database.transaction(handle, sql_script)` — execute a SQL script atomically; rollback on error.
- `database.schema_version(handle)` — return SQLite schema version.
- `database.close(handle)` — close and release a handle.

Parameters are bound separately from SQL. Do not concatenate untrusted input into SQL strings. Database handles are process-local integer handles; close them when finished.

## Example

See `examples/part24_database.jvs`.

## Scope and limitations

This first source API uses SQLite, synchronous calls, and positional SQL parameters. It does not yet provide connection pooling, async queries, ORM models, migrations, or array-literal parameter lists. Query rows are returned as Javser arrays of objects.
