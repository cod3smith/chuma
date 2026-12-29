<!--
SPDX-FileCopyrightText: 2026 Kelyn <kelyn.njeri@gmail.com>

SPDX-License-Identifier: Apache-2.0
-->

# Chuma: design for project 1

Chuma is Swahili for iron, a nod to Rust.

## Why

You want to master how compilers, interpreters and kernels work by building
them, and end up with languages you can really code in.

The long path, in order:

1. **Chuma**, a systems language: what if Rust and Go had a baby
2. **Iris**, an Elixir-like language whose VM is written in Chuma
3. **Atlas**, a Unix-like kernel with a shell, written in Chuma plus a little assembly

This document covers only the first project: Chuma, up to running small
programs in an interpreter.

## How we work

- The core code is written by hand, one TODO at a time. Scaffolding, tests and
  a short lesson come first.
- Every TODO has a failing test that tells you when it is done.
- Hints come before answers.

## Goals

- Run small Chuma programs from a file: numbers, booleans, strings, variables,
  `if`, `while`, functions, structs.
- Catch type errors before the program runs.
- Report every error with its line and column.

## Not in this project

Native code, ownership checks, tasks and channels, a standard library, editor
support. All but editor support are planned under "After the interpreter" below.

## What would make this a failure

- Working code you can't explain.
- A clever design that hides the ideas you are here to learn.

## Constraints

- Written in Rust using only its standard library. No parser generators, since
  hand-writing those parts is the point.

## Approaches considered

| Approach | Trade-off |
|---|---|
| **Interpreter first, native compiler later (chosen)** | You run real programs early, and the same front end feeds the compiler later. The interpreter itself is slow. |
| Straight to native code through LLVM | Fast programs sooner, but LLVM hides code generation and is a large thing to learn at the same time. Chosen as the step after the interpreter. |
| Translate Chuma to C | Least work to get native speed, but teaches the least about machine code. |

## Language direction

```
struct Point { x: int, y: int }

fn dist2(p: Point) -> int {
    return p.x * p.x + p.y * p.y
}

fn main() {
    let p = Point { x: 3, y: 4 }
    print(dist2(p))
}
```

- From Go: small syntax, fast builds, and later lightweight tasks and channels.
- From Rust: ownership instead of a garbage collector (a later project).
- Borrowing will only be allowed during function calls. That removes lifetime
  annotations, at the cost of not storing references inside structs.

## Shape of the code

```
source text -> lexer -> tokens -> parser -> syntax tree -> checker -> interpreter
```

Each stage is one file in `src/`. Each can be tested without the later ones.

The full layout is in [structure.md](structure.md).

## After the interpreter

Agreed on 2026-12-30. None of this changes project 1.

### Native code: LLVM first

```
checked syntax tree -> LLVM text -> clang -> native program
```

- The compiler writes LLVM's text format and runs `clang` on it. That keeps the
  standard-library-only rule and lets you read exactly what you generate.
- `clang` becomes a required tool for building Chuma programs.
- The interpreter stays, as a check: both must give the same answers.
- A tiny handwritten backend comes later, to learn how machine code is made. It
  is a learning exercise, not a replacement for LLVM.

### Libraries: three layers, in this order

1. **C libraries.** Declare a C function, then call it:

   ```
   extern "C" fn sqlite3_libversion() -> cstring
   ```

   C can break Chuma's safety rules, so each library gets a small safe wrapper.
   Rust libraries work only if they offer a C interface.
2. **A standard library written in Chuma.** Strings, lists, maps and files
   first, then networking and tasks. A small core of it must work without an
   operating system, because Atlas can't use most C libraries.
3. **Packages.** Imported straight from a Git address, as in Go.

Iris gets its libraries through Chuma functions.

### Still to decide

- How Chuma marks unsafe code. C calls and Atlas both need it, so settle this
  before milestone 7 in the roadmap.

## Left to the builder

Names inside functions, helper functions, and the wording of error messages.
