# Part 9 — Parser and AST

Part 9 introduces a structured front end for Javser. The goal is to move away from independent line-oriented validators and toward one source pipeline that produces a reusable abstract syntax tree (AST).

## Roadmap

1. 9.1 — AST foundations
2. 9.2 — Token model
3. 9.3 — Lexer
4. 9.4 — Expression parser
5. 9.5 — Statement parser
6. 9.6 — Block and control-flow parser
7. 9.7 — Function and call parser
8. 9.8 — Syntax diagnostics and source locations
9. 9.9 — AST validation and formatting
10. 9.10 — Runtime integration

## Part 9.1 — AST foundations

The new src/ast/ module defines syntax-tree types without performing parsing yet.

### Module structure

    src/ast/
    ├── mod.rs
    ├── source.rs
    ├── expression.rs
    └── statement.rs

### Source locations

SourcePosition stores one-based line and column positions. SourceSpan stores a start and an exclusive end position so later lexer/parser diagnostics can point to the exact source range.

### Expressions

The expression model includes primitive literals, identifiers, unary and binary expressions, function calls, and grouped expressions. Operators are represented as enums so parser and runtime code can match them without re-reading source strings.

### Statements

The statement model includes variable declarations, assignments, expression statements, lexical blocks, if/else branches, for/while/loop, function declarations, return, break/continue, throw, and try/catch/finally structures.

Declared type names are represented as TypeName, allowing built-in types and future user-defined types to share the same AST shape.

### Scope of this milestone

Part 9.1 is deliberately data-model-only. It does not yet tokenize source, parse expressions, validate syntax, or replace the existing runtime parsers. Those are later milestones.

Run: cargo test --lib ast and cargo test --all-targets


## Part 9.2 — Token model

The new `src/tokens/` module provides the shared token representation used by the upcoming lexer and parser.

- `TokenKind` enumerates identifiers and literal categories.
- Reserved words are mapped exactly through `TokenKind::keyword`, so a longer identifier such as `letter` is not mistaken for `let`.
- Operators include arithmetic, compound assignment, equality, and ordering forms.
- Delimiters and punctuation include parentheses, braces, brackets, commas, colons, dots, and the function arrow.
- `Token` stores its kind, original lexeme, and `SourceSpan`.
- Newline and EOF tokens are represented explicitly for predictable parser boundaries.

Part 9.2 defines token data only. It does not scan source text; that is Part 9.3.

Run: `cargo test --lib tokens` and `cargo test --all-targets`.


## Part 9.3 — Lexer

Implemented `src/lexer/` with a public `lex(source)` function returning tokens or a collection of location-aware `LexError` values.

- Scans identifiers and all reserved words defined by the token model.
- Scans integer and decimal float literals; unary minus remains its own operator token.
- Scans quoted strings and decodes common escapes.
- Uses longest-match scanning for compound operators and comparisons.
- Preserves newlines, one-based line/column positions, and an explicit EOF token.
- Skips `//` line comments while retaining the newline after the comment.
- Reports unexpected characters and unterminated strings.

This stage tokenizes source only; grammar parsing follows in Part 9.4 and 9.5.

Run: `cargo test --lib lexer`.


## Part 9.4 — Expression parser

Implemented `src/parser/` with the public `parse_expression(source)` entry point. A precedence-climbing parser creates the existing AST expression nodes from lexer tokens.

- Supports integer, float, string, boolean, and null literals, plus identifiers.
- Supports unary negation and `not`.
- Supports arithmetic, comparison, equality, `and`, and `or` operators.
- Respects operator precedence and left associativity; parentheses override precedence.
- Preserves expression source spans and reports malformed or trailing input with source locations.
- Function-call postfix parsing is intentionally left for Part 9.7.

Run: `cargo test --lib parser`.


## Part 9.5 — Statement parser

Implemented `parse_statements(source)`, which returns a `Program` containing simple line-oriented AST statements.

- Inferred declarations: `let total = 10`.
- Typed declarations: `let name: string = "Javy"`.
- Assignments: `total = total + 1`.
- Compound assignments: `+=`, `-=`, `*=`, `/=`, `%=`.
- `return` with an optional expression, plus `break` and `continue`.
- Expression statements and source spans with original line numbers.
- Blank lines are ignored; malformed statements return location-aware parse errors.

This milestone intentionally does not parse braces, control-flow headers, function declarations, or call expressions. Those are handled by Parts 9.6 and 9.7.

Run: `cargo test --lib parser`.


## Part 9.6 — Block and control-flow parser

Implemented the public `parse_blocks(source)` API in `src/parser/blocks.rs`. It parses nested brace-delimited bodies and builds the existing AST nodes for:

- `if condition {` with chained `else if` and optional `else`.
- `while condition {` and unconditional `loop {`.
- Inclusive `for name from start to end {` ranges, with optional `step expression`.
- Nested control-flow blocks and ordinary statements inside their bodies.
- Missing and unexpected closing braces, malformed headers, and missing expressions are reported as location-aware parser errors.

The closing brace must currently appear on its own line. Function declarations and call expressions remain Part 9.7 work. The block parser is exposed as `javser::parser::parse_blocks`.

Run focused tests with: `cargo test --lib parser::blocks`.


## Part 9.7 — Function and call parser

Extended the block parser to recognize function declarations and build the existing AST function nodes.

- Function declarations use `fn name(parameters) -> return_type {`.
- Parameters require explicit types: `name: type`.
- Parameters may include default expressions: `title: string = "Guest"`.
- Function bodies reuse the recursive block parser, so ordinary statements and nested control-flow blocks are supported.
- Expression parsing now supports calls with zero or more comma-separated arguments, nested calls, and chained calls such as `factory()(value)`.
- Missing parameter types, return arrows, closing parentheses, and default values produce source-located parser errors.

Example:

```javser
fn greet(name: string, title: string = "Guest") -> string {
    return "Hello, " + title + " " + name
}

fn main() -> string {
    return greet("Javy")
}
```

The parser API remains `javser::parser::parse_blocks(source)`; it now parses function declarations together with control-flow blocks. Function calls are represented by `ExpressionKind::Call`. This milestone parses syntax only; it does not execute function calls.

Run: `cargo test --lib parser`.


## Part 9.8 — Syntax diagnostics and source locations

Added `javser::parser::render_diagnostics(source, filename, errors)` to render parser errors as compiler-style diagnostics.

- Shows the error message and source filename.
- Displays one-based line and column coordinates.
- Prints the relevant source line and a caret underline for the reported span.
- Supports multiple diagnostics in one output.
- Handles empty spans, end-of-file positions, and Unicode source columns.
- Multi-line spans are marked at their starting line; the parser's original `SourceSpan` remains available for tooling.

Example Rust usage:

```rust
use javser::parser::{parse_blocks, render_diagnostics};

let source = "fn main() {\\n    let value = 1 +\\n}";
if let Err(errors) = parse_blocks(source) {
    eprintln!("{}", render_diagnostics(source, "main.jvs", &errors));
}
```

Run focused tests with: `cargo test --lib parser::diagnostic`.


## Part 9.9 — AST validation and formatting

Added two public AST utilities:

- `validate_program(&Program)` checks structural invariants without pretending to perform type checking or name resolution. It detects empty declaration names, duplicate parameters, duplicate function signatures, required parameters after defaults, returns outside functions, loop-control statements outside loops, duplicate catch bindings, and try statements without catch/finally.
- `format_program(&Program)` renders canonical Javser source with four-space indentation, normalized spacing, escaped strings, and precedence-aware expression parentheses.

Validation errors carry a stable diagnostic code, message, and original source span. Public exports are available from `javser::ast`.

Run focused checks: `cargo test --lib ast::validate` and `cargo test --lib ast::format`.


## Part 9.10 — AST runtime integration

Added `runtime::execute_parsed_program(source, filename, context)` and the `run-ast` CLI command.

Pipeline:

1. `parse_blocks` converts source into a `Program`.
2. `validate_program` checks AST structural invariants before execution.
3. `format_program` renders canonical source from the validated AST.
4. The existing runtime engine executes that canonical representation.

Parser and validation errors include the filename and source line/column. Tests cover successful AST-backed execution, rejection of invalid AST structure before execution, and parser diagnostic context.

This milestone establishes the AST as the front-end entry point, while retaining the existing runtime execution adapter. It does not yet implement direct AST-node evaluation; that migration and broader runtime syntax support are later work.

Run `cargo test --lib runtime::ast_runtime` and `cargo run -- run-ast examples/part9_ast_runtime.jvs`.
