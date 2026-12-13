# Part 20 — Testing Framework

Javser supports named source-level test blocks:

    test "math works" {
        let answer: int = 2 + 3
        assert_eq(answer, 5)
        assert(answer > 0)
    }

## Commands

- javser test — recursively discovers .jvs files in tests/.
- javser test tests/unit — runs tests in a chosen directory.
- javser test tests/unit/math.jvs — runs one test file.

Each test block runs in a fresh AST interpreter context. A failed assertion or runtime/type error fails only that test; the runner continues and prints a per-test report. Any failed test returns exit code 1.

## Assertions

- assert(condition) — requires a boolean true value.
- assert_eq(actual, expected) — requires equal Javser values.
- assert_ne(actual, expected) — requires different Javser values.
- fail(message?) — explicitly fails the current test.

## Test discovery

A test file contains one or more top-level test "description" { blocks. Braces inside quoted strings and line comments are ignored while finding the end of each test. Nested control-flow blocks are supported by the ordinary Javser parser.

Example layout:

    project/
      javser.toml
      src/
        main.jvs
      tests/
        arithmetic.jvs
        strings.jvs

## Current boundaries

Tests execute independently and do not share mutable state. The initial runner executes test blocks, not Rust #[test] functions. Setup/teardown hooks, expected-error annotations, test filtering by name, snapshots, coverage, parallel execution, and automatic import path rebasing are not included yet. Keep import paths resolvable from the process working directory.
