mod types;
mod parse;
mod map;

use std::env;
use types::config::InputSource;
use parse::parse_args;
use map::{generate_map, read_map};

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = match parse_args(args) {
        Ok(cfg) => cfg,
        Err(msg) => {
            eprintln!("{}", msg);
            std::process::exit(1);
        }
    };

    let map = match config.source {
        InputSource::GridSize(size) => {
            match generate_map(size) {
                Ok(map) => map,
                Err(msg) => {
                    eprintln!("{}", msg);
                    std::process::exit(1);
                } 
            }
        }
        InputSource::FilePath(path) => {
            match read_map(path) {
                Ok(map) => map,
                Err(msg) => {
                    eprintln!("{}", msg);
                    std::process::exit(1);
                }
            }
        }
    };

    println!("{}", map);
}
