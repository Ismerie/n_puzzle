#[derive(Debug)]
enum InputSource {
    GridSize(usize),
    FilePath(String),
}

#[derive(Debug)]
enum Mode {
    AStar,
    UniformCost,
    GreedySearches
}

#[derive(Debug)]
enum Heuristic {
    Manhattan,
}

#[derive(Debug)]
pub struct Config {
    source: InputSource,
    mode: Mode,
    heuristic: Heuristic,
}

pub fn parse_args(args: &[String]) -> Result<Config, String> {
    if args.len() != 4 {
        return Err(format!(
            "Usage: {} <taille_ou_fichier.map> <astar|uniformcost|greedysearches> <manhattan>",
            args[0]
        ));
    }

    let source = if let Ok(size) = args[1].parse::<usize>() {
        if size < 3 {
            return Err(format!(
                "Taille de grille invalide : {} (attendu un entier >= 3)",
                size
            ));
        }
        InputSource::GridSize(size)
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
                "Mode invalide : '{}' (attendu 'astar', 'uniformcost' ou 'greedysearches')",
                other
            ));
        }
    };

    let heuristic = match args[3].trim() {
        "manhattan" => Heuristic::Manhattan,
        other => {
            return Err(format!(
                "Heuristique invalide : '{}' (seul 'manhattan' est accepté pour l'instant)",
                other
            ));
        }
    };

    Ok(Config {
        source,
        mode,
        heuristic,
    })
}
