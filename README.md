# csv_parser

A lightweight Rust command-line tool and library for extracting a single column from a CSV file.

> **Status:** early learning project. It works for simple CSV files, but it has known issues, listed under [Known Issues](#known-issues) and [TODO](#todo--planned-improvements).

## Features

- **Zero external dependencies:** built only with the Rust standard library (`std`).
- **1-based column indexing:** pass the natural column position, starting at `1`.
- **Input validation:** checks that the filename is given, that it has a `.csv` extension, that the file exists, and that the column argument is a whole number.
- **Custom error type:** `CsvError` is a plain enum with `Display`, `std::error::Error` (including `source()`), and `From` impls for `io::Error` and `ParseIntError`, so `?` works on both.
- **Line numbers in data errors:** a row with no value in the selected column reports its line number.
- **Blank lines skipped:** empty lines in the file are ignored.
- **Testable arguments:** `Config::new` takes any `impl Iterator<Item = String>`, so tests do not need real command-line arguments (`main` passes `env::args()`).
- **Library and CLI:** `lib.rs` exposes `Config`, `CsvError` and `parse_by_column` for reuse.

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

**Output (current behavior):**

```text
"id,name,email":
["Alice", "Bob"]
```

The first line is the **whole header row**, not the name of the selected column. This is a known issue (see below); the intended output is `"name":`.

### As a library

```rust
use std::env;
use csv_parser::{Config, CsvError, parse_by_column};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::new(env::args())?;
    let column_values = parse_by_column(&config)?;

    println!("Extracted {} rows", column_values.len());
    Ok(())
}
```

Because `CsvError` implements `std::error::Error`, `?` converts it into `Box<dyn Error>`. To react to a specific failure instead, match on the variant:

```rust
match Config::new(env::args()) {
    Ok(config) => { /* ... */ }
    Err(CsvError::FileNotFound) => eprintln!("That file does not exist"),
    Err(e) => eprintln!("{e}"),
}
```

Note: `parse_by_column` currently prints the header and the values itself, as well as returning the values. See the TODO list for the planned change.

## Error handling

The CLI prints an error message to `stderr` and exits with status code `1` for any `CsvError`:

| Variant                              | Meaning                                                                             |
| ------------------------------------ | ----------------------------------------------------------------------------------- |
| `FileMissingName`                    | no filename argument                                                                |
| `FileExtensionMissing`               | the filename has no extension                                                       |
| `FileExtensionInvalid`               | the extension is not `csv` (the check is case sensitive, so `data.CSV` is rejected) |
| `FileNotFound`                       | the file does not exist                                                             |
| `Io(io::Error)`                      | any other I/O failure (checking or reading the file)                                |
| `ColumnMissing`                      | no column argument                                                                  |
| `ColumnUnableToParse(ParseIntError)` | the column argument is not a whole number                                           |
| `HeaderNotFound`                     | the file is empty                                                                   |
| `ColumnNotFound { line }`            | a data row has no value in the selected column                                      |

`CsvError::source()` returns the wrapped `io::Error` or `ParseIntError`, so a reporter can walk the error chain. For now `Display` also includes the cause (`{e}`), because `main` prints only the top-level message. Once `main` prints the whole chain (or uses `anyhow`), the cause should be removed from `Display` so it is not shown twice.

## Testing

```bash
cargo test
```

Current tests (in `src/lib.rs`):

- `missing_filename`: no filename returns `CsvError::FileMissingName`
- `wrong_extension`: `data.txt` returns `CsvError::FileExtensionInvalid`

Errors are checked with `assert!(matches!(err, CsvError::Variant))`, because `CsvError` cannot derive `PartialEq` (`io::Error` does not implement it).

## Limitations

- Fields are split on plain commas. Quoted fields that contain commas (for example `"Smith, John",42`) are split incorrectly.
- Whitespace around values is not trimmed.
- The extension check is case sensitive.
- The `FileNotFound` message does not include the file name.

## Known Issues

- **Column `0` panics.** `Config::new` accepts `0`, and `parse_by_column` then computes `column - 1`, which underflows. In a debug build, `cargo run -- file.csv 0` crashes with "attempt to subtract with overflow".
- **The header line is printed whole.** `parse_by_column` prints the entire first line, not the header of the selected column.
- **A column past the end is not checked against the header.** For a header-only file, or when the header is shorter than the data, you get an empty result or an error on the first data row, instead of a clear "column not found in header" message.
- **The file is checked, then read.** `fs::exists` followed by `read_to_string` is redundant, and the file can change in between.
- **The library prints.** `parse_by_column` prints and also returns, so it is hard to test, and the output cannot be redirected by a caller.

## TODO / Planned Improvements

### Done

- [x] Replace `&'static str` errors with a custom `CsvError` enum (`Display`, `Error`, `source()`, `From<io::Error>`, `From<ParseIntError>`)
- [x] Wrap source errors instead of discarding them (`Io(io::Error)`)
- [x] Remove the `'a` lifetime that tied the error to `Config`
- [x] Fix the extension check with `Path::extension()`
- [x] Report line numbers for missing data (`ColumnNotFound { line }`)
- [x] Make `Config::new` testable with `impl Iterator<Item = String>`
- [x] First unit tests

### Bugs and correctness

- [ ] **Reject column `0`.** Use `column.checked_sub(1)` and add a `ColumnZero` variant, ideally in `Config::new`.
- [ ] **Print the selected column's header,** not the whole first line: `line.split(',').nth(idx)`, with a `ColumnNotFound`-style error for the header.
- [ ] **Remove the `fs::exists` pre-check.** Read the file directly and handle the `io::Error`, so the failure reason (not found, permission denied, is a directory) is reported accurately.
- [ ] **Include the file name** in `FileNotFound` and `Io` errors.
- [ ] **Trim fields** with `.trim()`, so `John, Sam` does not return `" Sam"`.
- [ ] **Decide on case-insensitive extensions** (`data.CSV`), or drop the extension check and let a parse error speak for itself.

### Design

- [ ] **Separate logic from printing.** Make the core function pure: take the file contents as `&str` and a column index, and return the data. Do reading and printing in a small `run` function and in `main`.
- [ ] **Return borrowed slices** (`Column<'_> { header: &str, values: Vec<&str> }`) to avoid a `.to_string()` per value.
- [ ] **Print the error chain in `main`** (or use `anyhow` with `.context(...)`), then remove `{e}` from `Display` so the cause is not duplicated.
- [ ] **Optional:** rewrite `CsvError` with `thiserror` (same generated code; `#[from]` gives `From` and `source()`).
- [ ] **Add `clap`.** Replace the hand-written argument validation with `clap` (`--help`, `--version`, and `--column` / `--header` options).
- [ ] **Tidy up:** use `use std::fmt;` instead of `use core::fmt;`, rename `mod test` to `mod tests` if needed, remove the unneeded `mut` on `args` and rename the unused `result` binding in `main.rs`, and run `cargo fmt` and `cargo clippy`.

### Features

- [ ] **Select a column by header name,** for example `csv_parser users.csv name`.
- [ ] **Handle quoted fields.** Try the `csv` crate, then compare the code and behavior with the hand-written parser.
- [ ] **Read with `BufReader` and `lines()`** instead of `read_to_string`, so large files do not have to fit in memory.
- [ ] **Optional extras:** a custom delimiter (`--delimiter`), several columns at once, and a count or summary mode.

### Tests

- [ ] **Column extraction** (needs a pure function or a temp file): the happy path, the last column, and a header-only file.
- [ ] **Edge cases:** column `0`, a column past the end, a short row (error with the line number), blank lines, and trailing whitespace.
- [ ] **Remaining error variants:** `FileExtensionMissing`, `FileNotFound`, `ColumnMissing`, `ColumnUnableToParse`, `HeaderNotFound`.
- [ ] **Unique temp file names per test,** because tests run in parallel (the `tempfile` crate later).
- [ ] **One integration test** in `tests/` that runs the binary on a small fixture file and checks the output and the exit code.
- [ ] **Make sure each new test fails once** when the code is deliberately broken, so a green test is known to mean something.

## License

This project is open source and available under the [MIT License](LICENSE).
