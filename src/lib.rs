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

pub fn parse_by_column<'a>(config: &'a Config) -> Result<Vec<String>, Box<dyn Error>> {
    let contents = fs::read_to_string(&config.filename)?;
    let header_name = contents.lines().nth(0).ok_or("Header not found")?;

    println!("{:?}:", header_name);

    let data: Result<Vec<String>, &'static str> = contents
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.split(",")
                .nth(config.column - 1)
                .ok_or("Unable to find data in column")
                .map(|x| x.to_string())
        })
        .collect();

    let result = data?;
    println!("{:?}", result);
    Ok(result)
}
