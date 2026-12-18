# n_puzzle

Projet 42 : résoudre un **taquin** (N-puzzle) de taille N × N avec l'algorithme **A\***, écrit en **Rust**.

Le programme lit (ou génère) une grille de départ, vérifie qu'elle est valide et soluble,
puis devra trouver la suite de coups qui mène à l'**état final en spirale** :

```
3×3            4×4
1 2 3           1  2  3  4
8 0 4          12 13 14  5
7 6 5          11  0 15  6
               10  9  8  7
```

(`0` représente la case vide.)

## Compilation

Le projet se compile avec le `Makefile` (qui appelle Cargo en mode optimisé) :

```sh
make         # compile et copie l'exécutable à la racine : ./n-puzzle
make clean   # supprime le dossier target/ (fichiers de compilation)
make fclean  # clean + supprime ./n-puzzle
make re      # fclean puis make
cargo test   # lance les tests unitaires
```

`make` ne recompile que si un fichier `.rs` de `src/` ou `Cargo.toml` a changé.
(Le crate s'appelle `src`, Cargo produit donc `target/release/src`, que le Makefile copie en `n-puzzle`.)

## Usage

```sh
./n-puzzle <taille|fichier.map> <mode> [heuristique] [--step]
```

| Argument | Valeurs possibles | Détail |
|---|---|---|
| `taille` ou `fichier.map` | un entier entre 3 et 255, ou un chemin finissant par `.map` | un entier génère une grille aléatoire avec `npuzzle-gen.py` (nécessite `python3`, lancé depuis la racine du projet) |
| `mode` | `astar`, `uniformcost`, `greedysearches` | algorithme de recherche |
| `heuristique` | `manhattan`, `euclidean`, `tiles` | obligatoire avec `astar` et `greedysearches`, interdite avec `uniformcost` |
| `--step` | (option, à n'importe quelle place) | mode **pas à pas** : à chaque état sorti de la file, affiche sa grille avec `f`, `g`, `h`, ses voisins côte à côte (leur `f` et ce qu'on en fait : ajouté, ignoré, mis à jour) et les plus petits `f` de la file ; `Entrée` passe à l'étape suivante, `q` + `Entrée` finit la recherche normalement. À utiliser sur un petit 3×3 |

La séquence des états est affichée en grilles encadrées côte à côte (autant que la largeur du terminal le permet), avec au-dessus de chaque grille le numéro de l'état et la pièce déplacée (`État 3 · 5 →`). Les couleurs (jaune : pièce déplacée, vert : bien placée, gris : vide) ne s'affichent que dans un terminal, pas quand la sortie est redirigée vers un fichier.

Exemples :

```sh
./n-puzzle maps/valid/solvable_3x3.map astar manhattan
./n-puzzle 4 greedysearches tiles
./n-puzzle maps/valid/solvable_4x4.map uniformcost
./n-puzzle maps/valid/solvable_3x3_easy.map astar manhattan --step
```

En cas d'erreur (arguments, fichier, map invalide, taquin insoluble), un message est affiché
sur la sortie d'erreur et le programme quitte avec le code `1`.

## Format des maps

```
# This puzzle is solvable      <- commentaire, ignoré
3                               <- taille N (entre 3 et 256)
0 7 8                           <- N lignes de N nombres
2 3 5
4 1 6   # fin de ligne ignorée aussi
```

Règles vérifiées par le parseur (`src/parse/map.rs`) :

- tout ce qui suit un `#` est ignoré, ainsi que les lignes vides ;
- la première ligne utile contient uniquement la taille N ;
- viennent ensuite exactement N lignes de N nombres, séparés par des espaces ou des tabulations ;
- uniquement des chiffres (pas de signe `+` ou `-`, pas de décimales) ;
- chaque valeur de `0` à `N² - 1` apparaît exactement une fois (donc un seul `0`) ;
- rien ne doit suivre la grille.

## Maps de test

Le dossier [`maps/`](maps/README.md) contient :

- `maps/valid/` : maps bien formées que le parseur doit accepter (dont `unsolvable_*`,
  valides en format mais insolubles) ;
- `maps/error/` : une seule erreur par fichier, décrite sur la première ligne (`# ERREUR attendue : ...`).

Tout tester d'un coup :

```sh
cargo build -q; for f in maps/valid/* maps/error/*; do echo "== $f"; ./n-puzzle "$f" astar manhattan 2>&1 | head -1; done
```

## Organisation du code

| Fichier | Rôle |
|---|---|
| `src/main.rs` | enchaîne les étapes : arguments → map → validation → but → solvabilité |
| `src/parse/args.rs` | lecture des arguments de la ligne de commande → `Config` |
| `src/types/config.rs` | types `Config`, `InputSource`, `Mode`, `Heuristic` |
| `src/map.rs` | génération d'une map (`npuzzle-gen.py`) ou lecture d'un fichier |
| `src/parse/map.rs` | parsing et validation du texte d'une map → `Puzzle` |
| `src/puzzle.rs` | struct `Puzzle` (grille stockée à plat dans un `Vec<u16>`, position du vide) |
| `src/goal.rs` | construction de l'état final en spirale |
| `src/display.rs` | affichage de la solution : séquence des états en grilles encadrées côte à côte, et mode pas à pas de la recherche (`--step`) |
| `src/solvability.rs` | test de solvabilité (parité des inversions, + ligne du vide si N est pair) |
| `npuzzle-gen.py` | générateur de taquins fourni avec le sujet |

## État d'avancement

Fait :

- [x] parsing des arguments
- [x] génération d'une map ou lecture d'un fichier
- [x] parsing et validation des maps
- [x] état final en spirale
- [x] test de solvabilité

À venir :

- [ ] génération des voisins (déplacements du vide)
- [ ] heuristiques : Manhattan, Euclidienne, tuiles mal placées
- [ ] algorithme A\* (puis bonus : uniform-cost et greedy search)
- [ ] affichage du résultat : complexité en temps et en mémoire, nombre de coups, suite des états
- [x] `Makefile`
