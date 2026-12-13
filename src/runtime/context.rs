use std::collections::HashMap;

use crate::data_structures::JavserValue;
use crate::error_handling::{ErrorKind, JavserError, JavserResult};

/// A value held by the Javser runtime.
pub type RuntimeValue = JavserValue;

/// Result type returned by runtime operations.
pub type RuntimeResult<T> = JavserResult<T>;

/// Runtime state shared while a Javser program is being executed.
///
/// Scopes are stored from outermost to innermost. Variable lookup and
/// assignment search from the innermost scope outwards.
#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeContext {
    scopes: Vec<HashMap<String, RuntimeValue>>,
}

impl RuntimeContext {
    /// Create a context with one global scope.
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
        }
    }

    /// Declare a variable in the current scope.
    ///
    /// A declaration cannot replace another variable in the same scope, but
    /// an inner scope may shadow a variable from an outer scope.
    pub fn define_variable(
        &mut self,
        name: impl Into<String>,
        value: RuntimeValue,
    ) -> RuntimeResult<()> {
        let name = name.into();
        if !is_valid_identifier(&name) {
            return Err(JavserError::syntax(format!(
                "Invalid variable name '{}'",
                name
            )));
        }

        let scope = self.scopes.last_mut().ok_or_else(|| {
            JavserError::runtime("Runtime context has no active scope")
        })?;

        if scope.contains_key(&name) {
            return Err(JavserError::with_kind(
                ErrorKind::Name,
                format!("Variable '{}' is already declared in this scope", name),
            ));
        }

        scope.insert(name, value);
        Ok(())
    }

    /// Read a variable from the nearest scope in which it is defined.
    pub fn get_variable(&self, name: &str) -> RuntimeResult<&RuntimeValue> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name))
            .ok_or_else(|| {
                JavserError::with_kind(
                    ErrorKind::Name,
                    format!("Undefined variable '{}'", name),
                )
            })
    }

    /// Assign a value to the nearest existing variable declaration.
    pub fn assign_variable(
        &mut self,
        name: &str,
        value: RuntimeValue,
    ) -> RuntimeResult<()> {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(slot) = scope.get_mut(name) {
                *slot = value;
                return Ok(());
            }
        }

        Err(JavserError::with_kind(
            ErrorKind::Name,
            format!("Cannot assign to undefined variable '{}'", name),
        ))
    }

    /// Enter a nested lexical scope.
    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    /// Leave the current scope. The global scope cannot be removed.
    pub fn pop_scope(&mut self) -> RuntimeResult<()> {
        if self.scopes.len() <= 1 {
            return Err(JavserError::runtime(
                "Cannot leave the global runtime scope",
            ));
        }
        self.scopes.pop();
        Ok(())
    }

    /// Return names visible from active scopes, without duplicates.
    pub fn visible_variable_names(&self) -> Vec<String> {
        let mut names = Vec::new();
        for scope in &self.scopes {
            for name in scope.keys() {
                if !names.contains(name) { names.push(name.clone()); }
            }
        }
        names
    }

    /// Return the number of active scopes, including the global scope.
    pub fn scope_depth(&self) -> usize {
        self.scopes.len()
    }

    /// Return the number of variables in the current scope.
    pub fn current_scope_variable_count(&self) -> usize {
        self.scopes.last().map_or(0, HashMap::len)
    }
}

impl RuntimeContext {
    /// Create a runtime context with the supplied global variables.
    pub fn with_globals(
        globals: HashMap<String, RuntimeValue>,
    ) -> RuntimeResult<Self> {
        let mut context = Self::new();
        for (name, value) in globals {
            context.define_variable(name, value)?;
        }
        Ok(context)
    }
}

fn is_valid_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(first) if first.is_ascii_alphabetic() || first == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_with_one_empty_global_scope() {
        let context = RuntimeContext::new();
        assert_eq!(context.scope_depth(), 1);
        assert_eq!(context.current_scope_variable_count(), 0);
    }

    #[test]
    fn defines_and_reads_global_variables() {
        let mut context = RuntimeContext::new();
        context
            .define_variable("answer", RuntimeValue::Int(42))
            .unwrap();
        assert_eq!(context.get_variable("answer").unwrap(), &RuntimeValue::Int(42));
    }

    #[test]
    fn rejects_duplicate_declarations_in_the_same_scope() {
        let mut context = RuntimeContext::new();
        context.define_variable("item", RuntimeValue::Int(1)).unwrap();
        let error = context
            .define_variable("item", RuntimeValue::Int(2))
            .unwrap_err();
        assert_eq!(error.code(), "E004");
    }

    #[test]
    fn rejects_invalid_identifiers() {
        let mut context = RuntimeContext::new();
        assert!(context
            .define_variable("not valid", RuntimeValue::Null)
            .is_err());
        assert!(context
            .define_variable("2starts_with_digit", RuntimeValue::Null)
            .is_err());
    }

    #[test]
    fn reports_undefined_variables_as_name_errors() {
        let context = RuntimeContext::new();
        let error = context.get_variable("missing").unwrap_err();
        assert_eq!(error.code(), "E004");
        assert!(error.message().contains("missing"));
    }

    #[test]
    fn assignment_updates_the_nearest_existing_binding() {
        let mut context = RuntimeContext::new();
        context.define_variable("count", RuntimeValue::Int(1)).unwrap();
        context.assign_variable("count", RuntimeValue::Int(2)).unwrap();
        assert_eq!(context.get_variable("count").unwrap(), &RuntimeValue::Int(2));
    }

    #[test]
    fn inner_scope_can_shadow_outer_variable() {
        let mut context = RuntimeContext::new();
        context.define_variable("name", RuntimeValue::String("outer".into())).unwrap();
        context.push_scope();
        context.define_variable("name", RuntimeValue::String("inner".into())).unwrap();

        assert_eq!(
            context.get_variable("name").unwrap(),
            &RuntimeValue::String("inner".into())
        );

        context.pop_scope().unwrap();
        assert_eq!(
            context.get_variable("name").unwrap(),
            &RuntimeValue::String("outer".into())
        );
    }

    #[test]
    fn assignment_inside_scope_updates_outer_binding_when_not_shadowed() {
        let mut context = RuntimeContext::new();
        context.define_variable("score", RuntimeValue::Int(10)).unwrap();
        context.push_scope();
        context.assign_variable("score", RuntimeValue::Int(20)).unwrap();
        assert_eq!(context.get_variable("score").unwrap(), &RuntimeValue::Int(20));
        context.pop_scope().unwrap();
        assert_eq!(context.get_variable("score").unwrap(), &RuntimeValue::Int(20));
    }

    #[test]
    fn global_scope_cannot_be_popped() {
        let mut context = RuntimeContext::new();
        let error = context.pop_scope().unwrap_err();
        assert_eq!(error.code(), "E003");
        assert_eq!(context.scope_depth(), 1);
    }

    #[test]
    fn assignment_does_not_implicitly_declare_variables() {
        let mut context = RuntimeContext::new();
        let error = context
            .assign_variable("new_name", RuntimeValue::Bool(true))
            .unwrap_err();
        assert_eq!(error.code(), "E004");
    }

    #[test]
    fn can_initialize_context_from_global_bindings() {
        let mut globals = HashMap::new();
        globals.insert("enabled".into(), RuntimeValue::Bool(true));
        let context = RuntimeContext::with_globals(globals).unwrap();
        assert_eq!(context.get_variable("enabled").unwrap(), &RuntimeValue::Bool(true));
    }
}

impl Default for RuntimeContext {
    fn default() -> Self {
        Self::new()
    }
}
