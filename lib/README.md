<!--
SPDX-FileCopyrightText: 2026 Kelyn <kelyn.njeri@gmail.com>

SPDX-License-Identifier: Apache-2.0
-->

# Chuma's own libraries

Written in Chuma, starting in milestone 9.

| Folder | Needs an operating system? | Holds |
|---|---|---|
| `core/` | No | strings, lists, maps |
| `std/` | Yes | files, then networking, tasks and channels |

`std` is built on `core`. `core` never uses `std`, because Atlas needs `core`
before it has an operating system.

**To decide in milestone 9:** how `core` gets memory for lists and maps when
there is no operating system to ask.
