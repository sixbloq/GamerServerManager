//! Terminal helpers: colors, headings and interactive prompts.

use std::io::{self, Write};

use anyhow::Result;

fn color_enabled() -> bool {
    std::env::var_os("NO_COLOR").is_none()
}

fn paint(code: &str, text: &str) -> String {
    if color_enabled() {
        format!("\x1b[{code}m{text}\x1b[0m")
    } else {
        text.to_string()
    }
}

pub fn bold(text: &str) -> String {
    paint("1", text)
}

pub fn dim(text: &str) -> String {
    paint("2", text)
}

pub fn green(text: &str) -> String {
    paint("92", text)
}

pub fn yellow(text: &str) -> String {
    paint("93", text)
}

pub fn red(text: &str) -> String {
    paint("91", text)
}

pub fn cyan(text: &str) -> String {
    paint("96", text)
}

pub fn header(text: &str) {
    println!("\n{}", bold(&format!("== {text} ==")));
}

pub fn info(label: &str) {
    println!("  {}  {label}", dim("·"));
}

pub fn ok(label: &str) {
    println!("  {}  {label}", green("✓"));
}

pub fn warn(label: &str) {
    println!("  {}  {label}", yellow("!"));
}

pub fn fail(label: &str) {
    println!("  {}  {label}", red("✗"));
}

/// Ask for a value, falling back to `default` when the answer is empty.
pub fn ask(prompt: &str, default: Option<&str>) -> Result<String> {
    loop {
        let suffix = default
            .map(|value| format!(" [{}]", dim(value)))
            .unwrap_or_default();
        print!("  {} {prompt}{suffix}: ", cyan("›"));
        io::stdout().flush()?;
        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            anyhow::bail!("entrada terminada (EOF)");
        }
        let value = line.trim();
        if value.is_empty() {
            if let Some(default) = default {
                return Ok(default.to_string());
            }
            println!("  {}  Este campo es obligatorio.", red("✗"));
            continue;
        }
        return Ok(value.to_string());
    }
}

/// Ask for an integer within `min..=max`.
pub fn ask_int(prompt: &str, default: u32, min: u32, max: u32) -> Result<u32> {
    loop {
        let raw = ask(prompt, Some(&default.to_string()))?;
        match raw.parse::<u32>() {
            Ok(number) if (min..=max).contains(&number) => return Ok(number),
            _ => println!("  {}  Debe ser un número entre {min} y {max}.", red("✗")),
        }
    }
}

/// Yes/no question; `default` is used when the answer is empty.
pub fn confirm(prompt: &str, default: bool) -> Result<bool> {
    let hint = if default { "S/n" } else { "s/N" };
    loop {
        let answer = ask(
            &format!("{prompt} ({hint})"),
            Some(if default { "s" } else { "n" }),
        )?;
        match answer.to_lowercase().as_str() {
            "s" | "si" | "sí" | "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(false),
            _ => println!("  Responde s o n."),
        }
    }
}
