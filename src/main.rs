mod types;
mod parse;
mod map;
mod puzzle;
mod goal;
mod solvability;
mod solver;
mod display;

use std::env;
use types::config::InputSource;
use parse::args::parse_args;
use map::{generate_map, read_map};
use parse::map::parse_map;
use goal::goal;
use solvability::is_solvable;
use solver::{solve, Step};
use display::{print_sequence, Stepper};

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
    println!("Grille de départ :");
    println!("{}", puzzle);

    // Insoluble n'est pas une erreur : on prévient et on sort proprement.
    if !is_solvable(&puzzle, &goal_tiles) {
        println!("Ce taquin est insoluble : impossible d'atteindre l'état final en spirale.");
        return;
    }
    println!("Ce taquin est soluble.\n");

    // 4. On cherche la solution (A*, greedy ou uniform-cost selon le mode).
    //    Avec --step, on montre chaque étape de la recherche.
    let result = if config.step {
        let mut stepper = Stepper::new(&goal_tiles, &config.mode, config.heuristic.as_ref());
        let mut on_step = |step: &Step| stepper.show(step);
        solve(&puzzle, &goal_tiles, &config.mode, config.heuristic.as_ref(), Some(&mut on_step))
    } else {
        solve(&puzzle, &goal_tiles, &config.mode, config.heuristic.as_ref(), None)
    };
    let solution = match result {
        Some(solution) => solution,
        None => {
            eprintln!("Aucune solution trouvée.");
            std::process::exit(1);
        }
    };

    println!("Complexité en temps : {}", solution.time_complexity);
    println!("Complexité en taille : {}", solution.size_complexity);
    println!("Nombre de coups : {}", solution.moves);

    println!("\nSéquence des états :");
    print_sequence(&solution.path, &goal_tiles);
}
