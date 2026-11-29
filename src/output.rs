// SPDX-License-Identifier: GPL-3.0-only

use std::io::{self, Write};

const REMNANTS: &str = include_str!("../assets/remnants.dat");

// TMP progress bar
pub fn progress(percent: usize) {
    let width = 20;
    let filled = percent.min(100) * width / 100;

    let dots = "•".repeat(filled);
    let empty = " ".repeat(width - filled);

    print!("\r  [\x1b[34m{dots}\x1b[0m{empty}] {percent}%");

    io::stdout().flush().unwrap();
}

// Output messages for normal, warnings, errors, and success.
pub fn info(message: &str) {
    println!("\x1b[34m[HIKA]:\x1b[0m {message}");
}

pub fn warn(message: &str) {
    eprintln!("\x1b[33m[HIKA]:\x1b[0m {message}");
}

pub fn error(message: &str) {
    eprintln!("\x1b[31m[HIKA]:\x1b[0m {message}");
}

pub fn success(message: &str) {
    println!("\x1b[32m[HIKA]:\x1b[0m {message}");
}

// Gentoo inspired messages
pub fn begin(message: &str) {
    print!("\x1b[34m[HIKA]:\x1b[0m {message}...");
    io::stdout().flush().unwrap();
}

// Every system has an ORIGIN.
pub fn end(success: bool) {
    if success {
        println!(" \x1b[32m[ ok ]\x1b[0m");
    } else {
        println!(" \x1b[31m[ !! ]\x1b[0m");
    }
}

fn rot13(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            'a'..='z' => ((c as u8 - b'a' + 13) % 26 + b'a') as char,
            'A'..='Z' => ((c as u8 - b'A' + 13) % 26 + b'A') as char,
            _ => c,
        })
        .collect()
}

pub(crate) fn chronicle() {
    print!("{}", rot13(REMNANTS));
}
