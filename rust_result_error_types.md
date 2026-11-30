# Rust `Result<T, E>` Error Types Cheat Sheet

A quick reference for choosing the right `Err` type (`E`) in Rust functions, when to use each, and how to handle `Option` and `Result` values inside them.

---

## Summary Comparison

| `Err` Type           | Best Use Case                                                 | Handles `Option<T>`               | Handles Other `Result<T, E>`                                         |
| :------------------- | :------------------------------------------------------------ | :-------------------------------- | :------------------------------------------------------------------- |
| **`&'static str`**   | Tiny functions with fixed, static error messages              | `.ok_or("msg")?`                  | `.map_err(\|_\| "msg")?`                                             |
| **`String`**         | Simple scripts/CLIs needing dynamic error text (`format!`)    | `.ok_or_else(\|\| format!(...))?` | `.map_err(\|e\| e.to_string())?`                                     |
| **Custom `enum`**    | Libraries & production apps needing structured error matching | `.ok_or(MyErr::Missing)?`         | `?` (needs `impl From`, or `#[from]`) or `.map_err(MyErr::Variant)?` |
| **`Box<dyn Error>`** | Prototypes, or `main.rs` where you only print the error       | `.ok_or("msg")?`                  | `?` (automatic for any `Error`)                                      |
| **`anyhow::Error`**  | Applications & CLIs needing rich context & stack traces       | `.context("msg")?`                | `.context("msg")?`                                                   |
| **`()` (Unit)**      | Boolean-like failures where _why_ it failed doesn't matter    | `.ok_or(())?`                     | `.map_err(\|_\| ())?`                                                |

**Rule of thumb:**

- `lib.rs` (library code): concrete custom enum (`thiserror` once you understand the manual version)
- `main.rs` (application code): `Box<dyn Error>` or `anyhow`

---

## 1. Static String (`&'static str`)

**When to use:** Small helper functions or parsers where all failure messages are known at compile time and require zero heap allocation.

**Limits:** callers can't match on the cause, can't attach runtime data, and the original error is lost.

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

## 3. Custom Error `enum` (with `Display`, `Error`, `From`, and `source()`)

**When to use:** Libraries and production code where callers need to programmatically `match` on specific error causes.

### The pieces and what each one does

| Piece                  | Purpose                                                                         | If you skip it                                              |
| :--------------------- | :------------------------------------------------------------------------------ | :---------------------------------------------------------- |
| `#[derive(Debug)]`     | Required supertrait of `Error`                                                  | Compile error                                               |
| `impl Display`         | Human-readable message                                                          | Compile error                                               |
| `impl Error`           | Marks the type as a standard Rust error (works with `Box<dyn Error>`, `anyhow`) | Can't be boxed or used with `anyhow`                        |
| `impl From<SourceErr>` | Lets `?` convert a source error into your enum                                  | `?` fails to compile; use `.map_err(...)` at each call site |
| `fn source()`          | Exposes the wrapped cause so tools can walk the error chain                     | Still compiles; the cause is hidden from error reporters    |

`From` and `source()` solve **different problems**: `From` is about _conversion_ (compile time, makes `?` work); `source()` is about _reporting_ (runtime, shows the cause chain).

### Full manual example

```rust
use std::error::Error;
use std::fmt;
use std::io;
use std::num::ParseIntError;

// `pub` so callers can name the type and `match` on variants
#[derive(Debug)]
pub enum AppError {
    // Plain variants (no underlying cause)
    Missing,
    InvalidExtension,

    // Wrapping variants: keep the original error, don't discard it
    Io(io::Error),
    InvalidColumn(ParseIntError),
}

// 1. Display: describe THIS level only
impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Missing => write!(f, "Missing required file path"),
            AppError::InvalidExtension => write!(f, "File must have a .csv extension"),
            AppError::Io(_) => write!(f, "I/O error"),
            AppError::InvalidColumn(_) => write!(f, "Column must be a valid integer"),
        }
    }
}

// 2. Error + source(): expose the wrapped cause
impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            AppError::Io(e) => Some(e),
            AppError::InvalidColumn(e) => Some(e),
            _ => None, // plain variants have no cause
        }
    }
}

// 3. From: one impl per source error type, enables `?`
impl From<io::Error> for AppError {
    fn from(err: io::Error) -> Self {
        AppError::Io(err)
    }
}

impl From<ParseIntError> for AppError {
    fn from(err: ParseIntError) -> Self {
        AppError::InvalidColumn(err)
    }
}
```

### Returning custom errors

Because Rust functions return a `Result` (not a bare error), always wrap early returns in `Err(...)`. With a concrete error type no `.into()` is needed:

```rust
fn load(arg: Option<String>, col: &str) -> Result<(String, usize), AppError> {
    let path = arg.ok_or(AppError::Missing)?;       // Option -> AppError
    if !path.ends_with(".csv") {
        return Err(AppError::InvalidExtension);     // explicit early return needs Err(...)
    }
    let content = std::fs::read_to_string(path)?;   // io::Error -> AppError via From
    let column = col.parse::<usize>()?;             // ParseIntError -> AppError via From
    Ok((content, column))
}
```

### How `?` works (why `From` matters)

```rust
// `expr?` is roughly:
match expr {
    Ok(v) => v,
    Err(e) => return Err(From::from(e)),
}
```

The error type returned by `expr` is converted into your function's error type through `From`. If no `From` impl exists, `?` fails to compile.

### `From` vs `.map_err`

- `From` is one conversion per source type. Write once, use `?` everywhere.
- If the same source type means different things in different places (for example, two different `ParseIntError`s), `From` can't tell them apart. Use `.map_err` at the call site instead:

```rust
.parse::<usize>().map_err(AppError::InvalidColumn)?
.parse::<u32>().map_err(AppError::InvalidRowNumber)?
```

### `source()` and error chains

```rust
fn report(err: &dyn Error) {
    println!("error: {err}");
    let mut cur = err;
    while let Some(cause) = cur.source() {
        println!("  caused by: {cause}");
        cur = cause;
    }
}
```

With `source()` implemented:

```
error
```
