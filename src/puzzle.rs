use std::fmt;

// Représentation d'un taquin en mémoire.
//
// On stocke la grille "à plat" dans un seul Vec, ligne après ligne :
//   1 2 3
//   8 0 4   =>  tiles = [1, 2, 3, 8, 0, 4, 7, 6, 5]
//   7 6 5
// La case (ligne, colonne) se trouve à l'indice `ligne * size + colonne`.
// C'est plus simple et plus rapide qu'un Vec<Vec<u16>> : un seul bloc mémoire,
// facile à copier, comparer et hacher (ce qui servira beaucoup pour A*).

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Puzzle {
    pub size: u8,
    pub tiles: Vec<u16>,
    pub blank: u16,
}


impl fmt::Display for Puzzle {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let width = (self.size * self.size - 1).to_string().len();
        writeln!(f, "{}", self.size)?;
        for row in self.tiles.chunks(self.size.into()) {
            let cells: Vec<String> = row.iter().map(|v| format!("{:>width$}", v)).collect();
            writeln!(f, "{}", cells.join(" "))?;
        }
        Ok(())
    }
}

impl Puzzle {
    // Renvoie toutes les grilles atteignables en un seul coup (2 à 4).
    // Un coup = échanger le 0 avec une case voisine (haut, bas, gauche, droite).
    pub fn neighbors(&self) -> Vec<Puzzle> {
        let n = self.size as u16;
        let row = self.blank / n;
        let col = self.blank % n;
        let mut result = Vec::with_capacity(4);

        // Indices des cases voisines du 0, seulement si elles existent.
        let mut targets = Vec::with_capacity(4);
        if row > 0 {
            targets.push(self.blank - n); // haut
        }
        if row + 1 < n {
            targets.push(self.blank + n); // bas
        }
        if col > 0 {
            targets.push(self.blank - 1); // gauche
        }
        if col + 1 < n {
            targets.push(self.blank + 1); // droite
        }

        for target in targets {
            let mut next = self.clone();
            next.tiles.swap(self.blank.into(), target.into());
            next.blank = target;
            result.push(next);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Construit un 3x3 à partir d'une liste de cases.
    fn make(tiles: Vec<u16>) -> Puzzle {
        let blank = tiles.iter().position(|&t| t == 0).unwrap();
        Puzzle { size: 3, tiles, blank }
    }

    #[test]
    fn coin_a_2_voisins() {
        let p = make(vec![0, 1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(p.neighbors().len(), 2);
    }

    #[test]
    fn bord_a_3_voisins() {
        let p = make(vec![1, 0, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(p.neighbors().len(), 3);
    }

    #[test]
    fn milieu_a_4_voisins() {
        let p = make(vec![1, 2, 3, 8, 0, 4, 7, 6, 5]);
        assert_eq!(p.neighbors().len(), 4);
    }

    #[test]
    fn le_vide_est_bien_deplace() {
        let p = make(vec![1, 2, 3, 8, 0, 4, 7, 6, 5]);
        for next in p.neighbors() {
            // Le 0 est à sa nouvelle place, et blank pointe dessus.
            assert_eq!(next.tiles[next.blank], 0);
            // La case déplacée est maintenant à l'ancienne place du 0.
            assert_ne!(next.tiles[p.blank], 0);
        }
        // Exemple précis : glisser le 2 vers le bas (vide monte).
        let haut = &p.neighbors()[0];
        assert_eq!(haut.tiles, vec![1, 0, 3, 8, 2, 4, 7, 6, 5]);
        assert_eq!(haut.blank, 1);
    }
}
