# csv_parser

A lightweight Rust command-line tool and library for extracting a single column from a CSV file.

> **Status:** early learning project. It works for simple CSV files, but it has known issues, listed under [Known Issues](#known-issues) and [TODO](#todo--planned-improvements).

## Features

- **Zero external dependencies:** built only with the Rust standard library (`std`).
- **1-based column indexing:** pass the natural column position, starting at `1`.
- **Header-aware output:** prints the header name of the selected column, then the values below it.
- **Basic input validation:** checks the file extension, that the file exists, and that the column argument is a number.
- **Blank lines skipped:** empty lines in the file are ignored.
- **Library and CLI:** `lib.rs` exposes `Config` and `parse_by_column` for reuse.

## Prerequisites

- [Rust](https://rust-lang.org) 1.81 or later (needed for `std::fs::exists`)

## Installation

Clone the repository and build with Cargo:

```bash
git clone https://github.com/muhumairkhan/csv_parser.git
cd csv_parser
cargo build --release
```

## Usage

### Command line

Pass the path to a `.csv` file followed by the **1-based column number**:

```bash
cargo run -- <filename.csv> <column_number>
```

#### Example

Given a `users.csv` file:

```csv
id,name,email
1,Alice,alice@example.com
2,Bob,bob@example.com
```

Extract the 2nd column (`name`):

```bash
cargo run -- users.csv 2
```

**Output:**

```text
"name":
["Alice", "Bob"]
```

### As a library

```rust
use std::env;
use csv_parser::{Config, parse_by_column};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::new(env::args())?;
    let column_values = parse_by_column(&config)?;

    println!("Extracted {} rows", column_values.len());
    Ok(())
}
```

Note: `parse_by_column` currently prints the header and values itself, as well as returning them. See the TODO list for the planned change.

## Error handling

The CLI prints an error message to `stderr` and exits with status code `1` for:

- a missing filename or column argument
- a file extension other than `.csv`
- a missing or unreadable file
- a column argument that is not a whole number
- a column that does not exist in the header row
- a data row that has no value in the selected column

## Limitations

- Fields are split on plain commas. Quoted fields that contain commas (for example `"Smith, John",42`) are split incorrectly.
- Whitespace around values is not trimmed.
- Error messages do not say which line of the file caused the problem.

## Known Issues

- **Column `0` panics.** `Config` accepts `0`, and the later `column - 1` underflows. In a debug build, `cargo run -- file.csv 0` crashes with "attempt to subtract with overflow".
- **The extension check is wrong for some paths.** It uses `split(".").nth(1)`, which takes the second dot-separated piece, not the extension. `./data/file.csv` and `my.data.csv` are rejected, and `report.csv.bak` is accepted.
- **The file is checked, then read.** `fs::exists` followed by `read_to_string` is redundant, and the file can change in between.
- **The library prints.** `parse_by_column` prints the header and values and also returns the values, so it is hard to test. `main` currently ignores the returned value.

## TODO / Planned Improvements

### Bugs and correctness

- [ ] **Reject column `0`.** Use `column.checked_sub(1)` and return a clear error instead of underflowing.
- [ ] **Fix the extension check.** Use `std::path::Path::extension()`, or drop the check and let a parse error speak for itself (a `.txt` or `.tsv` file with commas works fine).
- [ ] **Remove the `fs::exists` pre-check.** Read the file directly and handle the `io::Error`, so the failure reason (not found, permission denied, is a directory) is reported accurately.
- [ ] **Trim fields.** Use `.trim()` so `John, Sam` does not return `" Sam"`.

### Design

- [ ] **Separate logic from printing.** Make the core function pure: take the file contents as `&str` and a column index, and return the data. Do reading and printing in a small `run` function and in `main`.
- [ ] **Return borrowed slices.** Return `Column<'_> { header: &str, values: Vec<&str> }`, so the output borrows from the input and avoids a `.to_string()` per value.
- [ ] **Use a proper error type.** Replace `&str` errors with a `thiserror` enum that keeps the path and the underlying `io::Error` (for example `ZeroColumn`, `Read { path, source }`, `NoHeader`, `ColumnNotFound(usize)`, `MissingField { line, column }`).
- [ ] **Report line numbers.** A missing field should say which line it was on (header is line 1).
- [ ] **Fix the error lifetime.** `Result<Vec<String>, &'a str>` ties the error to `config` even though the messages are literals; the error type above removes the problem.
- [ ] **Use `anyhow` in `main`.** `main` returns `anyhow::Result<()>`, and prints the error once.
- [ ] **Tidy up `main.rs`.** Remove the unused `mut` on `args` and the unused `result`; use `.next()` instead of `.nth(0)` in `lib.rs`.
- [ ] **Add `clap`.** Replace the hand-written argument validation with `clap` (`--help`, `--version`, and `--column` / `--header` options).

### Features

- [ ] **Select a column by header name,** for example `csv_parser users.csv name`.
- [ ] **Handle quoted fields.** Try the `csv` crate, then compare the code and behavior with the hand-written parser.
- [ ] **Read with `BufReader` and `lines()`** instead of `read_to_string`, so large files do not have to fit in memory.
- [ ] **Optional extras:** a custom delimiter (`--delimiter`), several columns at once, and a count or summary mode.

### Tests

- [ ] **Unit tests for column extraction:** the happy path, the last column, and a header-only file.
- [ ] **Unit tests for edge cases:** column `0`, a column past the end, a short row (error with the line number), blank lines, and trailing whitespace.
- [ ] **Unit tests for argument parsing** (or `clap` tests once it is added).
- [ ] **One integration test** in `tests/` that runs the binary on a small fixture file and checks the output and the exit code.
- [ ] **Run `cargo clippy` and `cargo fmt`** and fix every warning.

## License

This project is open source and available under the [MIT License](LICENSE).
