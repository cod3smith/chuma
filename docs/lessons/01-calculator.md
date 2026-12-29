<!--
SPDX-FileCopyrightText: 2026 Kelyn <kelyn.njeri@gmail.com>

SPDX-License-Identifier: Apache-2.0
-->

# Lesson 1: a calculator

A calculator already has the three stages that most interpreters have.
Here is `1 + 2 * 3` going through them:

```
text     1 + 2 * 3
tokens   Int(1)  Plus  Int(2)  Star  Int(3)  Eof
tree     (+ 1 (* 2 3))
answer   7
```

## Lexer: which characters belong together?

The lexer walks the text once. At each step it looks at the next character and
decides what kind of token starts there. `peek` looks without moving, and
`advance` consumes one character. If `advance` is the only thing that ever
moves, line and column tracking lives in one place and can't drift.

## Parser: what belongs to what?

Tokens are a flat list, but `1 + 2 * 3` has structure: the `*` belongs deeper
in the tree than the `+`. You'll use **precedence climbing**, also known as
Pratt parsing. Each operator gets a power, and `*` is stronger than `+`.

`parse_expr(min_power)` means: "read an expression, but only take operators at
least this strong."

```
left = read one operand
while the next token is an operator with power >= min_power:
    consume the operator
    right = parse_expr(power + 1)
    left  = (operator left right)
return left
```

Trace `10 - 4 - 3` by hand before you code it. Then ask what changes if the
recursive call uses `power` instead of `power + 1`. That single `+ 1` is what
makes subtraction group to the left.

## Interpreter: what is it worth?

To evaluate a tree, evaluate its children, then combine them. The recursion in
your code mirrors the recursion in the tree.

The interesting part is failure. In a systems language, overflow and division
by zero need a decision. Chuma's is to stop with a clear error, never to give a
wrong answer silently. Rust's `checked_add` and its relatives fit this well.

## Check yourself

After finishing, try answering these without looking at the code:

1. Why does the lexer produce an `Eof` token instead of just stopping?
2. Why does `-2 * 3` parse as `(* (- 2) 3)`?
3. Which stage rejects `1 $ 2`? `1 + `? `1 / 0`?
