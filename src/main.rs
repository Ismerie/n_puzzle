mod types;
mod parse;
mod map;
mod puzzle;

use std::env;
use types::config::InputSource;
use parse::args::parse_args;
use map::{generate_map, read_map};
use parse::map::parse_map;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = match parse_args(args) {
        Ok(cfg) => cfg,
        Err(msg) => {
            eprintln!("{}", msg);
            std::process::exit(1);
        }
    };

    // 1. On récupère le texte de la map (générée ou lue depuis un fichier).
    let map_text = match config.source {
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

    // 2. On transforme ce texte en `Puzzle` validé (taille, valeurs, doublons...).
    //    Même traitement dans les deux cas : la map générée passe aussi par la validation.
    let puzzle = match parse_map(&map_text) {
        Ok(puzzle) => puzzle,
        Err(msg) => {
            eprintln!("{}", msg);
            std::process::exit(1);
        }
    };

    println!("{}", puzzle);
    println!("{:?}", puzzle);
}
