use std::env;
use std::fs;

#[derive(Debug)]
pub struct Config {
    filename: String,
    column: u32,
}

impl Config {
    pub fn new(mut args: env::Args) -> Result<Self, &'static str> {
        // skip first arg(target file path)
        args.next();

        let filename = match args.next() {
            Some(name) => {
                // check valid file extension: only csv allowed
                name.split(".").nth(1).ok_or("Provide valid .csv filename");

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

        let column:u32 = match args.next() {
            Some(col) => {
                let Ok(parsed_col) = col.parse::<u32>() else {
                    return Err("Provide valid column number as integer");
                };
                parsed_col
            }, 
            None => {
                return  Err("Column not provided");
            }
        };

        Ok(Config {
            filename,
            column,
        })
    }
}
