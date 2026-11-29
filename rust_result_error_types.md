# Rust `Result<T, E>` Error Types Cheat Sheet

A quick reference for choosing the right `Err` type (`E`) in Rust functions, when to use each, and how to handle `Option` and `Result` values inside them.

---

## Summary Comparison

| `Err` Type | Best Use Case | Handles `Option<T>` | Handles Other `Result<T, E>` |
| :--- | :--- | :--- | :--- |
| **`&'static str`** | Tiny functions with fixed, static error messages | `.ok_or("msg")?` | `.map_err(\|_\| "msg")?` |
| **`String`** | Simple scripts/CLIs needing dynamic error text (`format!`) | `.ok_or_else(\|\| format!(...))?` | `.map_err(\|e\| e.to_string())?` |
| **Custom `enum`** | Libraries & production apps needing structured error matching | `.ok_or(MyErr::Missing)?` | `?` (via `From` or `thiserror`) |
| **`Box<dyn Error>`** | Prototypes mixing multiple error types without external crates | `.ok_or("msg")?` | `?` (automatic for any `Error`) |
| **`anyhow::Error`** | Applications & CLIs needing rich context & stack traces | `.context("msg")?` | `.context("msg")?` |
| **`()` (Unit)** | Boolean-like failures where *why* it failed doesn't matter | `.ok_or(())?` | `.map_err(\|_\| ())?` |

---

## 1. Static String (`&'static str`)
**When to use:** Small helper functions or parsers where all failure messages are known at compile time and require zero heap allocation.

```rust
fn get_arg(mut args: std::env::Args) -> Result<String, &'static str> {
    args.nth(1).ok_or("Missing filename argument")
}
```

---

## 2. Owned String (`String`)
**When to use:** Simple scripts or CLIs where you want to include dynamic runtime values (like a bad input or filename) in the error message without defining custom types.

```rust
fn read_name(name: Option<String>) -> Result<String, String> {
    name.ok_or_else(|| format!("Invalid input at index {}", 1))
}
```

---

## 3. Custom Error `enum` (with `From` or `thiserror`)
**When to use:** Libraries and production code where callers need to programmatically `match` on specific error causes.

```rust
enum AppError { Missing, Io(std::io::Error) }

fn load(arg: Option<String>) -> Result<String, AppError> {
    let path = arg.ok_or(AppError::Missing)?;
    std::fs::read_to_string(path).map_err(AppError::Io)
}
```

---

## 4. Boxed Trait Object (`Box<dyn std::error::Error>`)
**When to use:** Quick prototypes or single-file programs that combine multiple standard library error types (`io::Error`, `ParseIntError`, `&str`) using `?` with zero dependencies.

```rust
fn parse_arg(arg: Option<String>) -> Result<i32, Box<dyn std::error::Error>> {
    let val = arg.ok_or("Missing number")?;
    Ok(val.parse()?)
}
```

---

## 5. `anyhow::Result<T>` (`anyhow::Error`)
**When to use:** Applications, binaries, and CLI tools where you want ergonomic error propagation and human-readable `.context()` chains rather than matching on error variants.

```rust
use anyhow::{Context, Result};

fn load_config(arg: Option<String>) -> Result<String> {
    let path = arg.context("No config path provided")?;
    std::fs::read_to_string(&path).with_context(|| format!("Failed to read {path}"))
}
```

---

## 6. Unit Type (`()`)
**When to use:** Internal helpers where the caller only cares *whether* an operation succeeded or failed, not the reason (often converted to `Option` via `.ok()`).

```rust
fn validate(input: Option<&str>) -> Result<&str, ()> {
    input.filter(|s| !s.is_empty()).ok_or(())
}
```
