# Part 16 — Built-in Functions

Part 16 connects useful standard functions to the direct AST interpreter. Calls use the same parenthesized syntax as user-defined functions.

## Console

```javser
output("Hello")
input("Your name: ")
print_error("Something failed")
clear()
sleep(2)
```

`input` reads one line from standard input. `sleep` accepts seconds. `exit()` / `exit(code)` currently raises a dedicated runtime exit marker; clean process exit propagation is a documented follow-up limitation and should not be used inside catch blocks.

## Conversion and inspection

```javser
typeof(value)
to_string(value)
to_int("42")
to_float("3.14")
to_bool("true")
```

Conversions are explicit. `to_bool` accepts booleans, integer 0/1, and strings "true"/"false".

## Strings

```javser
len(text)
upper(text)
lower(text)
trim(text)
contains(text, "part")
starts_with(text, "Ja")
ends_with(text, "ser")
replace(text, "old", "new")
substring(text, 0, 3)
```

String length and substring indices count Unicode scalar values (Rust chars), not UTF-8 bytes. substring uses a half-open range: start inclusive, end exclusive.

## Math

```javser
abs(-10)
min(3, 9)
max(3, 9)
round(3.6)
floor(3.9)
ceil(3.1)
random(1, 100)
```

`random(min, max)` returns an inclusive integer. Integer overflow, invalid ranges, non-finite values, and invalid argument types produce runtime errors.

## Files, environment, and time

```javser
read_file("data.txt")
write_file("data.txt", "Hello")
append_file("data.txt", "\\nMore")
file_exists("data.txt")
delete_file("data.txt")
get_env("PORT")
current_time()
```

`current_time()` returns Unix seconds. File functions operate relative to the process working directory and should only be used with trusted paths. `get_env` returns an empty string when a variable is absent.

## Running and tests

```sh
cargo run -- run-ast examples/part16_builtins.jvs
cargo test --lib builtins
cargo test --lib interpreter
```

The built-in catalog currently contains 33 functions. The type checker recognizes their return types; runtime arity and value validation is enforced by the built-in dispatcher. Interactive input, sleep, terminal clearing, and exit behavior are environment-dependent.
