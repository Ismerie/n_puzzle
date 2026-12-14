// Représentation d'un taquin en mémoire.
//
// On stocke la grille "à plat" dans un seul Vec, ligne après ligne :
//   1 2 3
//   8 0 4   =>  tiles = [1, 2, 3, 8, 0, 4, 7, 6, 5]
//   7 6 5
// La case (ligne, colonne) se trouve à l'indice `ligne * size + colonne`.
// C'est plus simple et plus rapide qu'un Vec<Vec<u8>> : un seul bloc mémoire,
// facile à copier, comparer et hacher (ce qui servira beaucoup pour A*).
//
// `u8` suffit : une valeur va de 0 à 255, donc on peut gérer jusqu'à N = 16
// (16 × 16 - 1 = 255). Le 0 représente la case vide.

// `derive` demande au compilateur d'écrire automatiquement du code pour nous :
// - Debug     : permet d'afficher avec {:?}
// - Clone     : permet de dupliquer avec .clone()
// - PartialEq, Eq : permet de comparer avec ==
// - Hash      : permet de mettre un Puzzle dans un HashSet / HashMap (utile pour A*)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Puzzle {
    pub size: usize,    // N : la grille fait N × N
    pub tiles: Vec<u8>, // les N² cases, ligne par ligne
}
