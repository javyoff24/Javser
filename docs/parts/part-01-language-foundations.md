# Part 01 — Language Foundations

This guide introduces the Javser source-file format and the first commands used to check and run a program.

## Source files

Javser accepts both `.jv` and `.jvs` source-file extensions. Use one extension consistently within a project.

- `.jv` is the short extension used by the starter CLI example.
- `.jvs` is used by the language guides and larger examples.

## Your first program

Create a file named `hello.jv`:

```javser
fn main() -> int {
    let message = "Hello from Javser!"
    output(message)
    return 0
}
```

## Run and check

From the folder containing the file, run:

```sh
javser --version
javser run hello.jv
```

The `run` command executes the starter program through the CLI. For programs using the newer AST language pipeline, use the matching command documented with that feature, such as `javser run-ast file.jvs`.

## Next steps

Continue with [Part 02 — Operators](part-02-operators.md), then explore conditions, loops, functions, and the runtime.

> Javser is an experimental language. Check each guide for the exact syntax and implementation status of a feature.
