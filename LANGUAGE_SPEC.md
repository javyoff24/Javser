# Javser Language Specification

> Status: target language design. A feature described here is part of the language roadmap; it is not necessarily implemented by the current parser or runtime yet. The implementation is complete only when lexer, parser, AST, runtime/type-checker, CLI diagnostics, and tests all support it.

## 1. Source files and layout

- Source extensions: `.jvs` and `.jv`.
- UTF-8 source text.
- Statements are separated by newlines; semicolons may optionally separate statements.
- Braces delimit blocks. Whitespace is otherwise insignificant.
- Line comments: `// comment`; block comments: `/* comment */`.
- Identifiers begin with an ASCII letter or underscore and continue with letters, digits, or underscores.

## 2. Values and literals

Primitive values: `int`, `float`, `string`, `bool`, and `null`.

Collection and compound literals:
```javser
let numbers = [1, 2, 3]
let user = { name: "Javy", active: true }
let empty = []
let nested = { profile: { tags: ["rust", "backend"] } }
```

Strings support escapes (\\n, \\r, \\t, \\" and \\\\), multiline/raw forms, and interpolation:
```javser
let greeting = "Hello, {user.name}!"
```

Numeric forms should include decimal integers/floats, digit separators, and hexadecimal/binary/octal integer prefixes.

## 3. Declarations and assignment

```javser
let name: string = "Javy"  // immutable binding by default
const PORT: int = 8080     // compile-time constant
mut count: int = 0         // explicitly mutable binding
count += 1
```

Support inferred and explicit types, reassignment only for mutable bindings, compound assignment, and destructuring:
```javser
let [first, second] = [10, 20]
let { name, age } = user
```

## 4. Expressions and precedence

Operators, from lower to higher precedence:

1. assignment: `=`, `+=`, `-=`, `*=`, `/=`, `%=`
2. conditional: `condition ? yes : no`
3. null coalescing: `??`
4. logical OR: `or` / `||`
5. logical AND: `and` / `&&`
6. equality: `==`, `!=`
7. comparison/type/membership: `<`, `<=`, `>`, `>=`, `is`, `in`
8. ranges: `..`, `..=`
9. additive: `+`, `-`
10. multiplicative: `*`, `/`, `%`
11. bitwise: `|`, `^`, `&`, `<<`, `>>`
12. unary: `-`, `not` / `!`
13. postfix: calls, indexing, property access, optional access `?.`

Parentheses override precedence. Boolean operators must short-circuit. Assignment targets are identifiers, indexed values, or writable properties.

## 5. Access, calls, and functions

```javser
let first = numbers[0]
let displayName = user.profile.name
let safeName = user?.profile?.name ?? "Anonymous"

fn greet(name: string, punctuation: string = "!") -> string {
    return "Hello, {name}{punctuation}"
}

let double = (value) => value * 2
```

Support named and positional arguments, default parameters, lambdas/closures, recursion, and function values. Async functions use `async fn`; asynchronous expressions are awaited with `await`.

## 6. Control flow

```javser
if ready { run() } else if pending { wait() } else { stop() }

for item in items { print(item) }
for i from 0 to 10 step 2 { print(i) }
while running { tick() }
loop { break }

match status {
    200 => "ok",
    404 => "missing",
    _ => "error"
}
```

Support nested blocks, `break`, `continue`, `return`, ranges, pattern matching, guards, and exhaustive-match diagnostics.

## 7. User-defined types

```javser
struct User {
    id: int,
    name: string
}

enum Status {
    Pending,
    Active,
    Failed(string)
}

trait Display {
    fn display(self) -> string
}

impl Display for User {
    fn display(self) -> string {
        return self.name
    }
}
```

The design includes structs, enums, methods, traits/interfaces, implementations, constructors, generics, and visibility modifiers (`pub` and private-by-default). Class-style inheritance is not required; composition and traits are preferred.

## 8. Type system

Support primitive, collection, function, user-defined, generic, nullable, and union types:
```javser
fn find<T>(items: [T], predicate: (T) -> bool) -> T?
let result: string | null = null
```

Type inference is local and predictable. Nullability is explicit. Generic constraints are expressed through traits. Type errors should be reported before execution where static analysis can prove them.

## 9. Modules and visibility

```javser
import http
import { Router, Request } from "std/http"
export fn create_app() { }
pub struct User { id: int }
```

Support module paths, named imports/exports, aliases, re-exports, visibility, circular-dependency diagnostics, and deterministic module resolution.

## 10. Errors and resource control

Existing `try/catch/finally` and `throw` syntax is retained. Add typed error values, propagation with `?`, and deterministic cleanup with `defer`:
```javser
fn read_config() -> Config? {
    let file = open("app.json")?
    defer file.close()
    return parse(file)
}
```

## 11. Concurrency and generators

Retain `async fn` and `await`. Add task spawning/joining and channels only with a defined scheduler and cancellation model. `yield` defines generator/iterator suspension; it must not be confused with async suspension.

## 12. Lexer requirements

The lexer must use longest-match tokenization, preserve source spans, support nested block comments only if explicitly implemented, decode escapes consistently, and produce precise diagnostics for malformed numbers, strings, and comments. New operators must not conflict with existing `.`, `?`, `/`, or assignment tokens.

## 13. Compatibility and implementation rule

The grammar is not considered implemented merely because a token or parser production exists. Each feature must have:
1. lexer/token tests;
2. parser and AST tests;
3. runtime or compile-time semantic tests;
4. CLI error/diagnostic tests;
5. documentation examples that run successfully.

Features should be released incrementally behind tests while keeping this document as the target specification. Existing syntax such as `let`, `fn`, `if/else`, loops, `try/catch/finally`, `async/await`, and module support remains compatible.
