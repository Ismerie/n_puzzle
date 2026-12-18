use crate::utils::config::{InputSource, Mode, Heuristic, Config};
use crate::utils::consts::{MIN_MAP_SIZE, MAX_MAP_SIZE};

pub fn parse_args(args: Vec<String>) -> Result<Config, String> {
    // Option --step (à n'importe quelle place) : on la retire avant le reste.
    let step = args.iter().any(|a| a == "--step");
    let args: Vec<String> = args.into_iter().filter(|a| a != "--step").collect();

    if args.len() != 3 && args.len() != 4 {
        let modes = format!(
            "{}|{}|{}",
            Mode::ASTAR,
            Mode::UNIFORMCOST,
            Mode::GREEDYSEARCHES
        );
        let heuristics = format!(
            "{}|{}|{}",
            Heuristic::MANHATTAN,
            Heuristic::EUCLIDEAN,
            Heuristic::TILES
        );
    
        return Err(format!(
            "Usage: {} <taille_ou_fichier.map> <{}> <{}> [--step]",
            args[0], modes, heuristics
        ));
    }

    let source = if let Ok(size) = args[1].parse::<usize>() {
        if size < MIN_MAP_SIZE || size > MAX_MAP_SIZE {
            return Err(format!(
                "Taille de grille invalide : {} (attendu un entier >= {MIN_MAP_SIZE} et <= {MAX_MAP_SIZE})",
                size
            ));
        }
        InputSource::GridSize(size.try_into().unwrap())
    } else {
        let path = args[1].trim();
        if !path.ends_with(".map") {
            return Err(format!(
                "Nom de fichier invalide : '{}' (attendu un fichier terminé par .map)",
                path
            ));
        }
        InputSource::FilePath(path.to_string())
    };

    let mode = match args[2].trim() {
        "astar" => Mode::AStar,
        "uniformcost" => Mode::UniformCost,
        "greedysearches" => Mode::GreedySearches,
        other => {
            return Err(format!(
                "Mode invalide : '{}' (attendu '{}', '{}' ou '{}')",
                other,
                Mode::ASTAR,
                Mode::UNIFORMCOST,
                Mode::GREEDYSEARCHES
            ));
        }
    };

    let heuristic = if args.len() == 4 {
        let h = match args[3].trim() {
            "manhattan" => Heuristic::Manhattan,
            "euclidean" => Heuristic::Euclidean,
            "tiles" => Heuristic::Tiles,
            other => {
                return Err(format!(
                    "Heuristique invalide : '{}' (attendu '{}', '{}' ou '{}')",
                    other,
                    Heuristic::MANHATTAN,
                    Heuristic::EUCLIDEAN,
                    Heuristic::TILES
                ));
            }
        };
        Some(h)
    } else {
        None
    };

    match (&mode, &heuristic) {
        (Mode::UniformCost, Some(_)) => {
            return Err("Le mode 'uniformcost' n'accepte pas d'heuristique".to_string());
        }
        (Mode::AStar | Mode::GreedySearches, None) => {
            return Err(format!(
                "Le mode '{}' requiert une heuristique (attendu '{}', '{}' ou '{}')",
                args[2].trim(),
                Heuristic::MANHATTAN,
                Heuristic::EUCLIDEAN,
                Heuristic::TILES
            ));
        }
        _ => {}
    }

    Ok(Config {
        source,
        mode,
        heuristic,
        step,
    })
}
