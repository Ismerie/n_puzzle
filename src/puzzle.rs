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
    pub size: usize,
    pub tiles: Vec<u16>,
    pub blank: usize,
}


impl fmt::Display for Puzzle {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let width = (self.size * self.size - 1).to_string().len();
        writeln!(f, "{}", self.size)?;
        for row in self.tiles.chunks(self.size) {
            let cells: Vec<String> = row.iter().map(|v| format!("{:>width$}", v)).collect();
            writeln!(f, "{}", cells.join(" "))?;
        }
        Ok(())
    }
}
