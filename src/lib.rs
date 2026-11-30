use core::fmt;
use std::env;
use std::error::Error;
use std::fs;
use std::num::ParseIntError;
use std::io;

#[derive(Debug)]
pub struct Config {
    filename: String,
    column: usize,
}

#[derive(Debug)]
pub enum CsvError {
    // File Errors
    FileMissingName,
    FileExtensionInvalid,
    FileExtensionMissing,
    FileNotFound,
    Io(io::Error),

    //Column Errors
    ColumnMissing,
    ColumnUnableToParse(ParseIntError),

    // Content Errors
    HeaderNotFound,
    ColumnNotFound { line: usize },
}

impl fmt::Display for CsvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CsvError::FileMissingName => write!(f, "File arg missing"),
            CsvError::FileExtensionInvalid => write!(f, "Provide file with .csv extension"),
            CsvError::FileExtensionMissing => write!(f, "File extension missing"),
            CsvError::Io(e) => write!(f, "File not found: {e}"),
            CsvError::FileNotFound => write!(f, "File not found"),
            CsvError::Io(e) => write!(f, "I/O error: {e}"),

            //Column Errors
            CsvError::ColumnMissing => write!(f, "Column argument not provided"),
            CsvError::ColumnUnableToParse(e) => write!(f, "Provide valid column as integer: {e}"),

            // Content Errors
            CsvError::HeaderNotFound => write!(f, "Header not found"),
            CsvError::ColumnNotFound { line } => write!(f, "No data in column on line {line}"),
        }
    }
}

impl From<ParseIntError> for CsvError {
    fn from(err: ParseIntError) -> Self {
        CsvError::ColumnUnableToParse(err)
    }
}

impl From<io::Error> for CsvError {
    fn from(err: io::Error) -> Self {
        CsvError::Io(err)
    }
}

impl Error for CsvError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            CsvError::Io(e) => Some(e),
            CsvError::ColumnUnableToParse(e) => Some(e),
            _ => None,
        }
    }
}

const FILE_EXTENSION: &str = "csv";

impl Config {
    pub fn new(mut args: env::Args) -> Result<Self, CsvError> {
        // skip first arg(target file path)
        args.next();

        // get filename from args
        let filename = args.next().ok_or(CsvError::FileMissingName)?;

        // check file extension
        match filename.rsplit(".").nth(0) {
            Some(ext) => {
                if ext == FILE_EXTENSION {
                    ext
                } else {
                    return Err(CsvError::FileExtensionInvalid);
                }
            }
            // need .into() for returning str Err on Box dyn std Error
            None => return Err(CsvError::FileExtensionMissing),
        };

        // check if file exists
        // `?` only handles the Err case (I/O failure -> CsvError::Io via From).
        // Ok(false) is a successful answer, not an error, so we turn it into
        // FileNotFound ourselves.
        if !fs::exists(&filename)? {
            return Err(CsvError::FileNotFound);
        }

        let column = args
            .next()
            .ok_or(CsvError::ColumnMissing)?
            .parse::<usize>()?;

        Ok(Config { filename, column })
    }
}

pub fn parse_by_column(config: &Config) -> Result<Vec<String>, CsvError> {
    let contents = fs::read_to_string(&config.filename)?; // io::Error via From

    let header_name = contents.lines().next().ok_or(CsvError::HeaderNotFound)?;
    println!("{:?}:", header_name);

    let result = contents
        .lines()
        .enumerate()
        .skip(1)
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(i, line)| {
            line.split(',')
                .nth(config.column - 1)
                .map(str::to_string)
                .ok_or(CsvError::ColumnNotFound { line: i + 1 })
        })
        .collect::<Result<Vec<_>, _>>()?;

    println!("{:?}", result);
    Ok(result)
}
