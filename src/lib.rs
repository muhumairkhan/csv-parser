use core::fmt;
use std::env;
use std::error::Error;
use std::fs;

#[derive(Debug)]
pub struct Config {
    filename: String,
    column: usize,
}

#[derive(Debug)]
enum CsvError {
    // File Errors
    FileMissingName,
    FileExtensionInvalid,
    FileExtensionMissing,
    FileNotFound,
    FileCheckErr,

    //Column Errors
    ColumnMissing,
    ColumnUnableToParse,
}

impl fmt::Display for CsvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CsvError::FileMissingName => write!(f, "File arg missing"),
            CsvError::FileExtensionInvalid => write!(f, "Provide file with .csv extension"),
            CsvError::FileExtensionMissing => write!(f, "File extension missing"),
            CsvError::FileNotFound => write!(f, "File not found"),
            CsvError::FileCheckErr => write!(f, "Error checking file"),

            //Column Errors
            CsvError::ColumnMissing => write!(f, "Column argument not provided"),
            CsvError::ColumnUnableToParse => write!(f, "Provide valid column as integer"),
        }
    }
}

impl Error for CsvError {}

const FILE_EXTENSION: &str = "csv";

impl Config {
    pub fn new(mut args: env::Args) -> Result<Self, Box<dyn std::error::Error>> {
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
                    return Err(CsvError::FileExtensionInvalid.into());
                }
            }
            // need .into() for returning str Err on Box dyn std Error
            None => return Err(CsvError::FileExtensionMissing.into()),
        };

        // check if file exists
        match fs::exists(&filename) {
            Ok(true) => {}
            Ok(false) => {
                return Err(CsvError::FileNotFound.into());
            }
            Err(_) => {
                return Err(CsvError::FileCheckErr.into());
            }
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
