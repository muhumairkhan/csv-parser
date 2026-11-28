use std::env;
use std::fs;

#[derive(Debug)]
pub struct Config {
    filename: String,
    column: usize,
}

const FILE_EXTENSION: &str = "csv";

impl Config {
    pub fn new(mut args: env::Args) -> Result<Self, &'static str> {
        // skip first arg(target file path)
        args.next();

        let filename = match args.next() {
            Some(name) => {
                // check valid file extension: only csv allowed
                match name.split(".").nth(1) {
                    //.ok_or("Provide valid .csv filename");
                    Some(ext) => {
                        if ext != FILE_EXTENSION {
                            return Err("Provide valid .csv filename");
                        }
                    }
                    None => return Err("Provide valid .csv filename"),
                }
                // check file exists
                match fs::exists(&name) {
                    Ok(true) => {}
                    Ok(false) => {
                        return Err("File not found");
                    }
                    Err(_) => {
                        return Err("Error while checking file");
                    }
                }

                //if all ok return filename
                name
            }
            None => {
                return Err("Filename not provided");
            }
        };

        let column: usize = match args.next() {
            Some(col) => {
                let Ok(parsed_col) = col.parse::<usize>() else {
                    return Err("Provide valid column number as integer");
                };
                parsed_col
            }
            None => {
                return Err("Column not provided");
            }
        };

        Ok(Config { filename, column })
    }
}

pub fn parse_by_column<'a>(config: &'a Config) -> Result<Vec<String>, &'a str> {
    let Ok(contents) = fs::read_to_string(&config.filename) else {
        return Err("Unable to read file contents");
    };

    let header_name = match contents.lines().nth(0) {
        Some(line) => {
            let Some(name) = line.split(",").nth(config.column - 1) else {
                return Err("Column not found");
            };
            name
        }
        None => return Err("Unable to find header"),
    };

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
