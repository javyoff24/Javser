use super::parameters::Parameter;

/// Returns the number of arguments a caller must provide before defaults are applied.
pub fn required_parameter_count(parameters: &[Parameter]) -> usize {
    parameters.iter().filter(|parameter| parameter.default_value.is_none()).count()
}

/// Checks whether a supplied argument count can be completed using defaults.
pub fn validate_argument_count(name: &str, parameters: &[Parameter], supplied: usize) -> Result<(), String> {
    let required = required_parameter_count(parameters);
    let total = parameters.len();
    if supplied < required || supplied > total {
        return Err(format!(
            "Function '{}' expects {} to {} argument(s), received {}",
            name, required, total, supplied
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::functions::parameters::parse_parameters;

    #[test]
    fn counts_only_required_parameters() {
        let parameters = parse_parameters("name: string, age: int = 18").unwrap();
        assert_eq!(required_parameter_count(&parameters), 1);
    }

    #[test]
    fn accepts_argument_count_with_defaults() {
        let parameters = parse_parameters("name: string, age: int = 18").unwrap();
        assert!(validate_argument_count("greet", &parameters, 1).is_ok());
        assert!(validate_argument_count("greet", &parameters, 2).is_ok());
    }

    #[test]
    fn rejects_missing_required_argument() {
        let parameters = parse_parameters("name: string, age: int = 18").unwrap();
        assert!(validate_argument_count("greet", &parameters, 0).is_err());
    }
}
