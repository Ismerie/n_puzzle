// Lecture et validation d'un fichier de taquin (.map).
//
// Format attendu (exemple) :
//   # This puzzle is solvable      <- commentaire, ignoré
//   3                               <- taille N (N >= 3)
//   0 7 8                           <- N lignes de N nombres
//   2 3 5
//   4 1 6   # fin de ligne ignorée aussi
//
// Toutes les fonctions renvoient un `Result<_, String>` : soit `Ok(valeur)`,
// soit `Err(message)`. L'opérateur `?` sert à propager une erreur : si
// l'expression vaut `Err(e)`, la fonction s'arrête tout de suite et renvoie
// `Err(e)` à son appelant. C'est le même style que `parse_args`.

use crate::puzzle::Puzzle;
use crate::utils::consts::{MIN_MAP_SIZE, MAX_MAP_SIZE};

pub fn parse_map(content: &str) -> Result<Puzzle, String> {
    let mut lines = useful_lines(content);

    // 2. La première ligne utile donne N.
    let (line_no, first) = lines
        .next()
        .ok_or("Map invalide : fichier vide (aucune ligne utile)")?;
    let size = parse_size(line_no.try_into().unwrap(), first)?;

    // 3. Les N lignes suivantes sont les rangées de la grille.
    let mut tiles: Vec<u16> = Vec::with_capacity((size * size).into());
    for row in 0..size {
        let (line_no, line) = lines.next().ok_or(format!(
            "Map invalide : {size} lignes attendues pour la grille, seulement {row} trouvée(s)"
        ))?;
        let numbers = parse_row(line_no.try_into().unwrap(), line, size)?;
        tiles.extend(numbers); // on ajoute la rangée à la fin du Vec à plat
    }

    // 4. Il ne doit rien rester après la grille.
    if let Some((line_no, line)) = lines.next() {
        return Err(format!(
            "Map invalide (ligne {line_no}) : contenu en trop après la grille : '{line}'"
        ));
    }

    // 5. Chaque valeur de 0 à N²-1 doit apparaître exactement une fois.
    check_tiles(&tiles, size)?;

    // `position` renvoie Some(indice) du premier 0, ou None s'il n'y en a pas.
    let blank = tiles
        .iter()
        .position(|&v| v == 0)
        .ok_or("Map invalide : aucune case vide (0) trouvée")?;

    Ok(Puzzle { size, tiles, blank: blank.try_into().unwrap() })
}

fn useful_lines(content: &str) -> impl Iterator<Item = (usize, &str)> + '_ {
    content
        .lines()
        .enumerate() // ajoute l'indice : (0, ligne), (1, ligne), ...
        .map(|(i, line)| {
            let without_comment = match line.find('#') {
                Some(pos) => &line[..pos],
                None => line,
            };
            (i + 1, without_comment.trim())
        })
        .filter(|(_, line)| !line.is_empty()) // on saute les lignes vides
}

// `parse::<usize>()` accepte "+5" : on exige donc des chiffres seulement.
fn only_digits(word: &str) -> bool {
    !word.is_empty() && word.bytes().all(|b| b.is_ascii_digit())
}

fn parse_size(line_no: u8, line: &str) -> Result<u8, String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    if words.len() != 1 {
        return Err(format!(
            "Map invalide (ligne {line_no}) : la première ligne doit contenir uniquement la taille N, trouvé '{line}'"
        ));
    }
    if !only_digits(words[0]) {
        return Err(format!(
            "Map invalide (ligne {line_no}) : taille '{}' invalide (uniquement des chiffres attendus)",
            words[0]
        ));
    }
    let size: usize = words[0].parse::<usize>().map_err(|_| {
        format!(
            "Map invalide (ligne {line_no}) : taille '{}' invalide (entier attendu)",
            words[0]
        )
    })?;
    if size < MIN_MAP_SIZE {
        return Err(format!(
            "Map invalide (ligne {line_no}) : taille {size} trop petite (minimum {MIN_MAP_SIZE})"
        ));
    }
    if size > MAX_MAP_SIZE {
        return Err(format!(
            "Map invalide (ligne {line_no}) : taille {size} trop grande (maximum {MAX_MAP_SIZE})"
        ));
    }
    Ok(size as u8)
}

fn parse_row(line_no: u8, line: &str, size: u8) -> Result<Vec<u16>, String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    if words.len() != size.into() {
        return Err(format!(
            "Map invalide (ligne {line_no}) : {size} nombres attendus, {} trouvé(s)",
            words.len()
        ));
    }

    let max = size * size - 1;
    let mut row = Vec::with_capacity(size.into());
    for word in words {
        if !only_digits(word) {
            return Err(format!(
                "Map invalide (ligne {line_no}) : '{word}' invalide (uniquement des chiffres attendus)"
            ));
        }
        let value: u16 = word.parse::<u16>().map_err(|_| {
            format!("Map invalide (ligne {line_no}) : '{word}' n'est pas un entier positif")
        })?;
        if value > max.into() {
            return Err(format!(
                "Map invalide (ligne {line_no}) : valeur {value} hors limites (doit être entre 0 et {max})"
            ));
        }
        row.push(value);
    }
    Ok(row)
}

fn check_tiles(tiles: &[u16], size: u8) -> Result<(), String> {
    // seen[v] passe à true quand on rencontre la valeur v.
    let mut seen = vec![false; (size * size).into()];
    for &value in tiles {
        let v = value as usize;
        if seen[v] {
            return Err(format!("Map invalide : la valeur {v} apparaît plusieurs fois"));
        }
        seen[v] = true;
    }
    Ok(())
}

// Tests unitaires : lancés avec `cargo test`.
// `#[cfg(test)]` = ce module n'est compilé que pour les tests.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_with_comments() {
        let input = "# commentaire\n3\n0 7 8 # fin\n\n2 3 5\n4 1 6\n";
        let p = parse_map(input).unwrap();
        assert_eq!(p.size, 3);
        assert_eq!(p.tiles, vec![0, 7, 8, 2, 3, 5, 4, 1, 6]);
        assert_eq!(p.blank, 0);
    }

    #[test]
    fn valid_4x4_with_extra_spaces() {
        let input = "4\n  1  2  3  4\n12 13 14 5\n11  0 15 6\n10 9 8 7\n";
        let p = parse_map(input).unwrap();
        assert_eq!(p.size, 4);
        assert_eq!(p.tiles.len(), 16);
        assert_eq!(p.blank, 9); // ligne 2, colonne 1 : 2 * 4 + 1
    }

    #[test]
    fn errors() {
        assert!(parse_map("").is_err()); // vide
        assert!(parse_map("# que des commentaires\n\n").is_err()); // vide aussi
        assert!(parse_map("2\n0 1\n2 3\n").is_err()); // N < 3
        assert!(parse_map("abc\n").is_err()); // taille pas un nombre
        assert!(parse_map("3 3\n0 1 2\n3 4 5\n6 7 8\n").is_err()); // taille mal formée
        assert!(parse_map("3\n0 1 2\n3 4 5\n").is_err()); // ligne manquante
        assert!(parse_map("3\n0 1 2\n3 4\n5 6 7 8\n").is_err()); // mauvais compte
        assert!(parse_map("3\n0 1 2\n3 4 5\n6 7 9\n").is_err()); // hors limites
        assert!(parse_map("3\n0 1 2\n3 4 5\n6 7 7\n").is_err()); // doublon
        assert!(parse_map("3\n0 1 2\n3 4 5\n6 7 -8\n").is_err()); // négatif
        assert!(parse_map("3\n0 1 2\n3 4 5\n6 7 x\n").is_err()); // pas un nombre
        assert!(parse_map("3\n0 1 2\n3 4 5\n6 7 8\n9\n").is_err()); // en trop
        assert!(parse_map("+3\n0 1 2\n3 4 5\n6 7 8\n").is_err()); // signe + sur la taille
        assert!(parse_map("3\n0 1 2\n3 4 5\n6 7 +8\n").is_err()); // signe + sur une valeur
    }

    // Construit le texte d'une map N × N avec les valeurs 0, 1, 2, ... dans l'ordre.
    fn map_text(size: usize) -> String {
        let mut text = format!("{size}\n");
        for row in 0..size {
            let line: Vec<String> = (0..size).map(|col| (row * size + col).to_string()).collect();
            text.push_str(&line.join(" "));
            text.push('\n');
        }
        text
    }

    #[test]
    fn valid_17x17() {
        let p = parse_map(&map_text(17)).unwrap();
        assert_eq!(p.size, 17);
        assert_eq!(p.tiles.len(), 289);
        assert_eq!(*p.tiles.iter().max().unwrap(), 288);
    }

    #[test]
    fn size_limits() {
        assert!(parse_map(&map_text(256)).is_ok()); // la plus grande taille acceptée
        assert!(parse_map("257\n").is_err()); // trop grand pour des u16
    }
}
