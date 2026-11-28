# csv_parser

A lightweight Rust command-line tool and library for extracting specific columns from CSV files.

## Features

- **Zero External Dependencies:** Built entirely with the Rust standard library (`std`).
- **1-Based Column Indexing:** Easily extract any column by passing its natural column position (starting at `1`).
- **Input Validation:** Verifies `.csv` file extensions, file existence, and valid column bounds before processing.
- **Library & CLI Support:** Exposes `Config` and `parse_by_column` in `lib.rs` for reuse in other Rust projects.

## Prerequisites

- [Rust](https://rust-lang.org) (Edition 2021 or later; requires Rust `1.81+` for `std::fs::exists`)

## Installation

Clone the repository and build the project using Cargo:

```bash
git clone https://github.com
cd csv_parser
cargo build --release
```

## Usage

### Command Line

Pass the path to your `.csv` file followed by the **1-based column number** you want to extract:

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

### As a Library

You can call `csv_parser` directly from your own Rust code:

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

## Error Handling

The CLI exits with status code `1` and prints descriptive errors to `stderr` for invalid inputs, including:

- Missing filename or column arguments
- Non-`.csv` file extensions
- Missing or unreadable files
- Non-integer or out-of-bounds column numbers

## Limitations

- Assumes standard comma-separated values (`,`) without escaped commas inside quoted fields.
- Column indices are **1-based** (`0` will cause an underflow panic—consider validating `parsed_col == 0` in `Config::new`).

## License

This project is open source and available under the [MIT License](LICENSE).
