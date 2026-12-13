//! Part 7.10: cross-module integration tests for the error handling API.

use super::{
    call_with_error_context, catch_function_error, render_diagnostic,
    validate_custom_error_declarations, validate_error_code_declarations,
    validate_finally, validate_function_error_integration, validate_throw,
    validate_try_catch, CustomError, ErrorCodeRegistry, ErrorKind, JavserError,
    SourceLocation,
};

#[test]
fn custom_error_registry_and_diagnostic_work_together() {
    let declarations = r#"error DatabaseError code "E141""#;
    let parsed = validate_custom_error_declarations(declarations).unwrap();
    let codes = validate_error_code_declarations(declarations).unwrap();
    assert_eq!(parsed[0].name, "DatabaseError");
    assert_eq!(codes[0].code, "E141");

    let mut registry = ErrorCodeRegistry::new();
    registry.register(codes[0].name.clone(), codes[0].code.clone()).unwrap();

    let error = CustomError::new("DatabaseError", "connection refused")
        .unwrap()
        .into_javser_error();
    let error = registry.apply(error).unwrap()
        .at(SourceLocation::in_file("db.jvs", 3, 9))
        .with_note("database host did not respond")
        .with_help("check the DATABASE_URL setting");

    let rendered = render_diagnostic(&error, Some("fn connect() {\n    open_db()\n    query()\n}"));
    assert!(rendered.contains("error[E141] DatabaseError: connection refused"));
    assert!(rendered.contains("--> db.jvs:3:9"));
    assert!(rendered.contains("database host did not respond"));
    assert!(rendered.contains("check the DATABASE_URL setting"));
}

#[test]
fn function_boundaries_preserve_custom_code_and_diagnostic_context() {
    let mut registry = ErrorCodeRegistry::new();
    registry.register("PaymentError", "E142").unwrap();
    let base = CustomError::new("PaymentError", "card declined")
        .unwrap()
        .into_javser_error();
    let result = call_with_error_context("charge_order", || {
        call_with_error_context("contact_gateway", || {
            Err(registry.apply(base).unwrap())
        })
    });

    let caught = catch_function_error(result, |error| {
        assert_eq!(error.code(), "E142");
        assert_eq!(error.kind(), &ErrorKind::Custom("PaymentError".into()));
        assert!(error.notes().iter().any(|note| note.contains("contact_gateway")));
        assert!(error.notes().iter().any(|note| note.contains("charge_order")));
        Ok("recovered".to_string())
    }).unwrap();
    assert_eq!(caught, "recovered");
}

#[test]
fn source_validators_cover_try_throw_finally_and_function_context() {
    let function_source = r#"
fn load_user(id: int) -> string {
    if id < 0 {
        throw "invalid user id"
    }
    try {
        return fetch_user(id)
    } catch error {
        throw error
    } finally {
        close_user_session()
    }
}
"#;

    assert_eq!(validate_throw(function_source).unwrap().len(), 2);
    assert_eq!(validate_try_catch(function_source).unwrap().len(), 1);
    assert_eq!(validate_finally(function_source).unwrap().len(), 1);

    let report = validate_function_error_integration(function_source).unwrap();
    assert_eq!(report.functions_with_throw, vec!["load_user"]);
    assert_eq!(report.throw_statements, 2);
    assert_eq!(report.try_catch_blocks, 1);
}

#[test]
fn built_in_errors_keep_their_codes_through_function_context() {
    let error = call_with_error_context::<()>("parse_request", || {
        Err(JavserError::syntax("unexpected token")
            .at(SourceLocation::new(2, 4))
            .with_help("check the expression"))
    }).unwrap_err();

    assert_eq!(error.code(), "E001");
    assert_eq!(error.location(), Some(&SourceLocation::new(2, 4)));
    assert!(error.helps().iter().any(|help| help == "check the expression"));
    assert!(error.notes().iter().any(|note| note.contains("parse_request")));
}
