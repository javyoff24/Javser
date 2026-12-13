use javser::security::{
    generate_token, redact_secrets, resolve_existing_path,
    validate_header_value, validate_sql_identifier,
};

fn main() -> Result<(), String> {
    let token = generate_token(32)?;
    println!("Generated URL-safe token ({} chars)", token.len());

    let table = validate_sql_identifier("users")?;
    let content_type = validate_header_value("application/json")?;
    println!("Safe SQL identifier: {table}; content type: {content_type}");

    let safe_log = redact_secrets("api_key=do-not-log Bearer private-token");
    println!("{safe_log}");

    if let Ok(path) = resolve_existing_path("./examples", "part26_security.rs") {
        println!("Resolved inside trusted root: {}", path.display());
    }
    Ok(())
}
