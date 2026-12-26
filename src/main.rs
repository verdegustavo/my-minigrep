use my_minigrep::search;
use my_minigrep::search_case_insensitive;
use std::env;
use std::error::Error;
use std::fs;
use std::process;

fn main() {
    let config = Config::build(env::args()).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1)
    });

    if let Err(e) = run(config) {
        eprintln!("Application error: {e}");
        process::exit(1)
    }
}

struct Config {
    query: String,
    file_path: String,
    ignore_case: bool,
}

impl Config {
    fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next();

        let query = match args.next() {
            Some(first_arg) => first_arg,
            None => return Err("Din't get a query string."),
        };

        let file_path = match args.next() {
            Some(second_arg) => second_arg,
            None => return Err("Didn't get a file path to search on."),
        };

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config {
            query,
            file_path,
            ignore_case,
        })
    }
}

fn run(parameters: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(parameters.file_path)?;

    let result = if parameters.ignore_case {
        search_case_insensitive(&parameters.query, &contents)
    } else {
        search(&parameters.query, &contents)
    };

    for line in result {
        println!("{line}");
    }

    Ok(())
}
