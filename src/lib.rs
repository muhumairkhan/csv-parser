use std::env;
use std::error::Error;
use std::fs;

#[derive(Debug)]
pub struct Config {
    filename: String,
    column: usize,
}

const FILE_EXTENSION: &str = "csv";

impl Config {
    pub fn new(mut args: env::Args) -> Result<Self, Box<dyn Error>> {
        // skip first arg(target file path)
        args.next();

        // get filename from args
        let filename = args.next().ok_or("File argument not provided")?;

        // check file extension
        match filename.rsplit(".").nth(0) {
            Some(ext) => {
                if ext == FILE_EXTENSION {
                    ext
                } else {
                    return Err(("Provide valid .csv filename").into());
                }
            }
            // need .into() for returning str Err on Box dyn std Error
            None => return Err(("File extension not found on file").into()),
        };

        // check if file exists
        match fs::exists(&filename) {
            Ok(true) => {}
            Ok(false) => {
                return Err(("File not found").into());
            }
            Err(_) => {
                return Err(("Error while checking file").into());
            }
        }

        let column = args
            .next()
            .ok_or("Column arg not provide")?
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
