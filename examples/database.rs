use javser::database::Database;
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = Database::in_memory()?;
    db.execute_batch(
        "CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL, active INTEGER NOT NULL);"
    )?;

    db.execute(
        "INSERT INTO users (name, active) VALUES (?, ?)",
        &[json!("Javser"), json!(true)],
    )?;

    let users = db.query("SELECT id, name, active FROM users", &[])?;
    println!("{}", serde_json::to_string_pretty(&users)?);
    Ok(())
}
