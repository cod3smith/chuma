// SPDX-FileCopyrightText: 2026 Kelyn <kelyn.njeri@gmail.com>
//
// SPDX-License-Identifier: Apache-2.0

//! Provided: an interactive prompt. Try it with `cargo run`.

use std::io::{self, Write};

fn main() -> io::Result<()> {
    println!("Chuma calculator. Press Ctrl-D to quit.");
    let mut line = String::new();
    loop {
        print!("> ");
        io::stdout().flush()?;
        line.clear();
        if io::stdin().read_line(&mut line)? == 0 {
            println!();
            return Ok(());
        }
        if line.trim().is_empty() {
            continue;
        }
        match chuma::run(&line) {
            Ok(value) => println!("{value}"),
            Err(error) => println!("error: {error}"),
        }
    }
}
