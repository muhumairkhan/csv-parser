# Rust `Result<T, E>` Error Types Cheat Sheet

A quick reference for choosing the right `Err` type (`E`) in Rust functions, when to use each, and how to handle `Option` and `Result` values inside them.

---

## Summary Comparison

| `Err` Type           | Best Use Case                                                  | Handles `Option<T>`               | Handles Other `Result<T, E>`     |
| :------------------- | :------------------------------------------------------------- | :-------------------------------- | :------------------------------- |
| **`&'static str`**   | Tiny functions with fixed, static error messages               | `.ok_or("msg")?`                  | `.map_err(\|_\| "msg")?`         |
| **`String`**         | Simple scripts/CLIs needing dynamic error text (`format!`)     | `.ok_or_else(\|\| format!(...))?` | `.map_err(\|e\| e.to_string())?` |
| **Custom `enum`**    | Libraries & production apps needing structured error matching  | `.ok_or(MyErr::Missing)?`         | `?` (via `From` or `thiserror`)  |
| **`Box<dyn Error>`** | Prototypes mixing multiple error types without external crates | `.ok_or("msg")?`                  | `?` (automatic for any `Error`)  |
| **`anyhow::Error`**  | Applications & CLIs needing rich context & stack traces        | `.context("msg")?`                | `.context("msg")?`               |
| **`()` (Unit)**      | Boolean-like failures where _why_ it failed doesn't matter     | `.ok_or(())?`                     | `.map_err(\|_\| ())?`            |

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

## 3. Custom Error `enum` (with `Display`, `Error`, & `From`)

**When to use:** Libraries and production code where callers need to programmatically `match` on specific error causes.

### Implementing `fmt::Display` and `std::error::Error`

To integrate cleanly with Rust's ecosystem (`?`, `Box<dyn Error>`, `anyhow`), your custom error must implement `Debug`, `Display`, and `Error`:

```rust
use std::error::Error;
use std::fmt;
use std::io;

#[derive(Debug)]
enum AppError {
    Missing,
    Io(io::Error),
}

// 1. Required for human-readable error formatting
impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Missing => write!(f, "Missing required file path"),
            AppError::Io(err) => write!(f, "I/O error: {}", err),
        }
    }
}

// 2. Marks the type as a standard Rust Error (methods are optional)
impl Error for AppError {}

// 3. Optional: Enables `?` to auto-convert `io::Error` into `AppError`
impl From<io::Error> for AppError {
    fn from(err: io::Error) -> Self {
        AppError::Io(err)
    }
}
```

### Returning Custom Errors

Because Rust functions return a `Result` (not a bare error), always wrap early returns in `Err(...)`:

```rust
fn load(arg: Option<String>) -> Result<String, AppError> {
    let path = arg.ok_or(AppError::Missing)?;
    if path.is_empty() {
        return Err(AppError::Missing); // Explicit early return requires Err(...)
    }
    let content = std::fs::read_to_string(path)?; // Auto-converts via `impl From<io::Error>`
    Ok(content)
}
```

---

## 4. Boxed Trait Object (`Box<dyn std::error::Error>`)

**When to use:** Quick prototypes or single-file programs that combine multiple standard library or custom error types (`io::Error`, `ParseIntError`, `AppError`) using `?` with zero dependencies.

### Why You Need `.into()` on Manual Returns

Implementing `Error` unlocks a blanket conversion (`From<E> for Box<dyn Error>`), **not** automatic boxing:

- **Stack vs. Heap:** Your custom error (`AppError`) is a concrete value on the stack, whereas `Box<dyn Error>` is a heap-allocated trait object. Rust requires `.into()` (or `Box::new(...)`) on manual `return Err(...)` statements so heap allocations stay explicit.
- **Why `?` doesn't need `.into()`:** The `?` operator automatically desugars into `return Err(From::from(err))`, wrapping in `Err` and calling `.into()` behind the scenes.

```rust
fn parse_arg(arg: Option<String>) -> Result<i32, Box<dyn std::error::Error>> {
    let val = arg.ok_or(AppError::Missing)?; // `?` boxes AppError automatically
    if val == "0" {
        return Err(AppError::Missing.into()); // Manual return requires `Err(...)` + `.into()`
    }
    Ok(val.parse()?) // `?` boxes ParseIntError automatically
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

**When to use:** Internal helpers where the caller only cares _whether_ an operation succeeded or failed, not the reason (often converted to `Option` via `.ok()`).

```rust
fn validate(input: Option<&str>) -> Result<&str, ()> {
    input.filter(|s| !s.is_empty()).ok_or(())
}
```
