mod types;
mod parse;
mod map;
mod puzzle;
mod goal;
mod solvability;
mod solver;

use std::env;
use types::config::InputSource;
use parse::args::parse_args;
use map::{generate_map, read_map};
use parse::map::parse_map;
use goal::goal;
use solvability::is_solvable;
use solver::solve;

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

    // 3. On construit le but (spirale) et on vérifie qu'il est atteignable.
    let goal_tiles = match goal(puzzle.size as u16) {
        Ok(tiles) => tiles,
        Err(msg) => {
            eprintln!("{}", msg);
            std::process::exit(1);
        }
    };
    if !is_solvable(&puzzle, &goal_tiles) {
        eprintln!("Ce taquin est insoluble : impossible d'atteindre l'état final en spirale.");
        std::process::exit(1);
    }
    println!("Ce taquin est soluble.");

    println!("{}", puzzle);
    println!("{:?}", puzzle);
    println!("{}", map_text);

    // 4. On cherche la solution (A*, greedy ou uniform-cost selon le mode).
    match solve(&puzzle, &goal_tiles, &config.mode, config.heuristic.as_ref()) {
        Some(solution) => {
            println!("Nombre de coups : {}", solution.moves);
            println!("Complexité en temps : {}", solution.time_complexity);
            println!("Complexité en taille : {}", solution.size_complexity);
            println!("Séquence des états :");
            for state in &solution.path {
                println!("{}", state);
            }
        }
        None => {
            eprintln!("Aucune solution trouvée.");
            std::process::exit(1);
        }
    }

    for size in 3..6 {
        match goal(size) {
            Ok(grid) => {
                let n = size as usize;
                for row in 0..n {
                    for col in 0..n {
                        print!("{:3} ", grid[row * n + col]);
                    }
                    println!();
                }
            }
            Err(e) => eprintln!("Erreur : {}", e),
        }
    }
}
