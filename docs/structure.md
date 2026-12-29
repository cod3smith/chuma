<!--
SPDX-FileCopyrightText: 2026 Kelyn <kelyn.njeri@gmail.com>

SPDX-License-Identifier: Apache-2.0
-->

# Chuma folder structure

Create a folder when its first real file arrives, not before. The number in
brackets is the roadmap milestone that brings it.

```
chuma/
  README.md
  TODO.md                 roadmap and current TODOs
  Cargo.toml
  docs/
    design.md             what we decided, and why
    structure.md          this file
    lessons/              one per milestone
  src/                    the compiler, written in Rust
    main.rs               the chuma command
    lib.rs                connects the stages
    error.rs              errors with positions, used by every stage
    token.rs  lexer.rs    text to tokens
    ast.rs  parser.rs     tokens to a tree
    interp.rs             runs the tree directly
    checker/              [4]  rejects bad programs
      types.rs            [4]
      ownership.rs        [8]
    codegen/              [6]  tree to native code
      llvm.rs             [6]
      handwritten.rs      side quest
    packages.rs           [11] fetches imports from Git
  lib/                    Chuma's own libraries, written in Chuma
    core/                 [9]  works without an operating system
    std/                  [9]  files, networking, tasks; built on core
  runtime/                [10] task scheduler linked into every program
  tests/
    lexer.rs  parser.rs  interp.rs
    programs/             [3]  Chuma programs with their expected output
  examples/               [5]  programs worth reading
```

## Rules

1. **One stage, one file.** When a file gets hard to find your way around, turn
   it into a folder with the same name: `lexer.rs` becomes `lexer/mod.rs` plus
   its parts. Code that uses it doesn't change.
2. **Stages only look backwards.** The parser may use tokens. The lexer must
   never know the parser exists.
3. **`core` never uses `std`.** Atlas depends on this.
4. **Every program in `tests/programs/` runs twice** once milestone 6 is done:
   in the interpreter and as native code. The outputs must match.

Chuma source files end in `.chu`.

## How the three projects connect

```
~/Mirrors/
  chuma/    uses neither of the others
  iris/     built with chuma
  atlas/    built with chuma, and runs iris at the end
```

They stay separate projects, side by side. Nothing in Chuma may depend on Iris
or Atlas.
