<!--
SPDX-FileCopyrightText: 2026 Kelyn <kelyn.njeri@gmail.com>

SPDX-License-Identifier: Apache-2.0
-->

# Chuma TODO list

**Goal:** run small Chuma programs in an interpreter you wrote yourself.
**Design:** [docs/design.md](docs/design.md)

**How each TODO works**

1. Find `TODO n` in the code and read the comment above it.
2. Run its test and watch it fail, for example `cargo test todo_01`.
3. Replace `todo!()` with your code until the test passes.
4. Stuck? Ask for a hint. Finished a part? Ask for a review.

Rules: standard library only, and every error carries a line and column.

## Milestone 1: calculator (ready to start)

Lesson: [docs/lessons/01-calculator.md](docs/lessons/01-calculator.md)

**Part A: lexer**, text to tokens, in `src/lexer.rs`

- [ ] TODO 1: `peek` and `advance`, tracking line and column
- [ ] TODO 2: `skip_trivia`, for spaces, newlines and `//` comments
- [ ] TODO 3: `number`, with an error when it doesn't fit in 64 bits
- [ ] TODO 4: `next_token`, for symbols, numbers, end of file and unknown characters

**Part B: parser**, tokens to a tree, in `src/parser.rs`

- [ ] TODO 5: `parse_primary`, whole numbers only
- [ ] TODO 6: `parse_unary`, for `-5` and `--5`
- [ ] TODO 7: `infix_op`, the precedence table
- [ ] TODO 8: `parse_expr`, the heart of the parser
- [ ] TODO 9: parentheses, back in `parse_primary`
- [ ] TODO 10: `parse`, rejecting leftovers such as `1 2`

**Part C: interpreter**, tree to answer, in `src/interp.rs`

- [ ] TODO 11: numbers and negation
- [ ] TODO 12: `+ - * / %`, with an error on overflow
- [ ] TODO 13: an error on division by zero

**Done when** `cargo test` is all green, and `cargo run` answers
`(1 + 2) * -3` with `-9`.

## Later milestones

Each gets its own lesson, scaffolding and tests when you reach it, shaped by
how the previous one went.

- [ ] **2. Variables and choices:** `let`, assignment, booleans, comparisons,
      `if`, `while`, blocks and scope. Done when a loop can sum 1 to 100.
- [ ] **3. Functions:** calls, `return`, recursion, running a file, and a clear
      error instead of a crash when nesting or recursion goes too deep. Done
      when recursive Fibonacci works.
- [ ] **4. Type checker:** `int`, `bool`, function signatures, errors before the
      program runs. Done when `1 + true` is rejected without running.
- [ ] **5. Strings and structs:** the `Point` program in the design runs. This
      finishes project 1.

## After project 1

The reasoning is in the design, under "After the interpreter".

- [ ] **6. Native code through LLVM:** write LLVM text and build it with `clang`.
      Done when compiled Fibonacci gives the same answer as the interpreter.
- [ ] **7. C libraries:** `extern "C"`, linking, and a marker for unsafe code.
      Done when a Chuma program prints the version of a C library.
- [ ] **8. Ownership checks:** moves, and borrows during function calls. Done
      when using a moved value is rejected before the program runs.
- [ ] **9. Standard library:** strings, lists, maps and files, with a core that
      works without an operating system. Done when a Chuma program can count
      the words in a file.
- [ ] **10. Tasks, channels and networking.** Done when a small server handles
      several clients at once.
- [ ] **11. Packages:** imports from a Git address. Done when one Chuma project
      uses another.

Side quest, any time after 6: a tiny backend that produces machine code without
LLVM.

## Known limit in milestone 1

The smallest 64-bit number, `-9223372036854775808`, is rejected, because the
lexer sees `9223372036854775808` before the minus sign is applied. It makes a
good puzzle once everything else works.
