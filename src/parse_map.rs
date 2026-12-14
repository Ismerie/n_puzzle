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

use std::fs;

use crate::puzzle::Puzzle;

/// Taille maximale : les cases sont des `u8` (0..=255), donc N² - 1 <= 255.
const MAX_SIZE: usize = 16;

/// Lit le fichier puis parse son contenu.
/// À appeler avec le chemin de `InputSource::FilePath` fourni par `parse_args`.
pub fn read_map_file(path: &str) -> Result<Puzzle, String> {
    // `map_err` transforme l'erreur système (io::Error) en String lisible.
    let content = fs::read_to_string(path)
        .map_err(|e| format!("Impossible de lire '{path}' : {e}"))?;
    parse_map(&content)
}

/// Parse le contenu texte d'une map.
/// Séparé de `read_map_file` pour pouvoir le tester sans créer de fichier.
pub fn parse_map(content: &str) -> Result<Puzzle, String> {
    // 1. On garde seulement les lignes "utiles", avec leur numéro d'origine
    //    (pour des messages d'erreur précis du genre "ligne 4 : ...").
    let mut lines = useful_lines(content);

    // 2. La première ligne utile donne N.
    //    `ok_or` transforme un Option (Some/None) en Result (Ok/Err).
    let (line_no, first) = lines
        .next()
        .ok_or("Map invalide : fichier vide (aucune ligne utile)")?;
    let size = parse_size(line_no, first)?;

    // 3. Les N lignes suivantes sont les rangées de la grille.
    let mut tiles: Vec<u8> = Vec::with_capacity(size * size);
    for row in 0..size {
        let (line_no, line) = lines.next().ok_or(format!(
            "Map invalide : {size} lignes attendues pour la grille, seulement {row} trouvée(s)"
        ))?;
        let numbers = parse_row(line_no, line, size)?;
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

    Ok(Puzzle { size, tiles })
}

/// Renvoie un itérateur sur les lignes non vides, sans commentaires.
/// Chaque élément est un couple (numéro de ligne à partir de 1, texte nettoyé).
///
/// `impl Iterator<...>` veut dire "un type qui est un itérateur", sans avoir
/// à écrire son nom exact (qui serait très long). `'_` indique que les
/// morceaux de texte renvoyés empruntent `content` : pas de copie.
fn useful_lines(content: &str) -> impl Iterator<Item = (usize, &str)> + '_ {
    content
        .lines()
        .enumerate() // ajoute l'indice : (0, ligne), (1, ligne), ...
        .map(|(i, line)| {
            // Tout ce qui suit un '#' est un commentaire : on le coupe.
            let without_comment = match line.find('#') {
                Some(pos) => &line[..pos],
                None => line,
            };
            (i + 1, without_comment.trim())
        })
        .filter(|(_, line)| !line.is_empty()) // on saute les lignes vides
}

/// Parse la ligne de taille : un seul nombre, entre 3 et MAX_SIZE.
fn parse_size(line_no: usize, line: &str) -> Result<usize, String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    if words.len() != 1 {
        return Err(format!(
            "Map invalide (ligne {line_no}) : la première ligne doit contenir uniquement la taille N, trouvé '{line}'"
        ));
    }
    let size: usize = words[0].parse().map_err(|_| {
        format!(
            "Map invalide (ligne {line_no}) : taille '{}' invalide (entier attendu)",
            words[0]
        )
    })?;
    if size < 3 {
        return Err(format!(
            "Map invalide (ligne {line_no}) : taille {size} trop petite (minimum 3)"
        ));
    }
    if size > MAX_SIZE {
        return Err(format!(
            "Map invalide (ligne {line_no}) : taille {size} trop grande (maximum {MAX_SIZE})"
        ));
    }
    Ok(size)
}

/// Parse une rangée : exactement `size` nombres, chacun entre 0 et N²-1.
fn parse_row(line_no: usize, line: &str, size: usize) -> Result<Vec<u8>, String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    if words.len() != size {
        return Err(format!(
            "Map invalide (ligne {line_no}) : {size} nombres attendus, {} trouvé(s)",
            words.len()
        ));
    }

    let max = size * size - 1;
    let mut row = Vec::with_capacity(size);
    for word in words {
        // On parse d'abord en usize (et pas directement en u8) pour pouvoir
        // dire "hors limites" plutôt qu'un message obscur si la valeur dépasse 255.
        // Un nombre négatif comme "-3" échoue ici, car usize est non signé.
        let value: usize = word.parse().map_err(|_| {
            format!("Map invalide (ligne {line_no}) : '{word}' n'est pas un entier positif")
        })?;
        if value > max {
            return Err(format!(
                "Map invalide (ligne {line_no}) : valeur {value} hors limites (doit être entre 0 et {max})"
            ));
        }
        row.push(value as u8); // conversion sûre : value <= max <= 255
    }
    Ok(row)
}

/// Vérifie que chaque valeur 0..N²-1 apparaît une seule fois.
/// On sait déjà qu'il y a N² valeurs, toutes dans [0, N²-1] :
/// "aucun doublon" suffit donc à garantir qu'aucune ne manque.
fn check_tiles(tiles: &[u8], size: usize) -> Result<(), String> {
    // seen[v] passe à true quand on rencontre la valeur v.
    let mut seen = vec![false; size * size];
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
    }

    #[test]
    fn valid_4x4_with_extra_spaces() {
        let input = "4\n  1  2  3  4\n12 13 14 5\n11  0 15 6\n10 9 8 7\n";
        let p = parse_map(input).unwrap();
        assert_eq!(p.size, 4);
        assert_eq!(p.tiles.len(), 16);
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
    }
}
