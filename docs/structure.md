<!--
SPDX-FileCopyrightText: 2026 Kelyn <kelyn.njeri@gmail.com>

SPDX-License-Identifier: Apache-2.0
-->

# Chuma folder structure

Everything below already exists, so every piece has a home from day one. A number
in brackets marks a placeholder and is the roadmap milestone
that fills it. Until then, the file holds only a note about what belongs in it. A
numbered folder holds only a README.

To list the placeholder files still waiting:

```bash
git grep -l "Placeholder: [a-z]"
```

When you add a file the layout doesn't list, add it here too, in the same commit.

```
chuma/
  README.md
  TODO.md                 roadmap and current TODOs
  Cargo.toml
  docs/
    design.md             what we decided, and why
    structure.md          this file
    lessons/              one per milestone, listed in its README
  src/                    the compiler, written in Rust
    main.rs               the chuma command
    lib.rs                connects the stages
    error.rs              errors with positions, used by every stage
    token.rs  lexer.rs    text to tokens
    ast.rs  parser.rs     tokens to a tree
    interp.rs             runs the tree directly
    checker/              rejects bad programs
      mod.rs              [4]
      types.rs            [4]
      ownership.rs        [8]
    codegen/              tree to native code
      mod.rs              [6]
      llvm.rs             [6]
      handwritten.rs      [side quest, after 6]
    packages.rs           [11] fetches imports from Git
  lib/                    Chuma's own libraries, written in Chuma
    core/                 works without an operating system
      string.chu          [9]
      list.chu            [9]
      map.chu             [9]
    std/                  needs an operating system; built on core
      files.chu           [9]
      net.chu             [10]
      tasks.chu           [10]
      channels.chu        [10]
  runtime/                [10] task scheduler linked into every program
  tests/
    lexer.rs  parser.rs  interp.rs
    checker.rs            [4]
    programs.rs           [3]  runs everything in programs/
    programs/             [3]  Chuma programs with their expected output
  examples/               programs worth reading
    point.chu             runs at the end of milestone 5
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
