pub mod heuristic;

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use crate::puzzle::Puzzle;
use crate::types::config::{Heuristic, Mode};
use heuristic::{evaluate, goal_positions};

// Un état rencontré pendant la recherche.
struct Node {
    puzzle: Puzzle,
    g: u32,                // nb de coups depuis le départ
    h: u32,                // estimation du nb de coups restants
    parent: Option<usize>, // indice du parent dans `nodes` (None = départ)
    closed: bool,          // déjà exploré ?
}

pub struct Solution {
    pub path: Vec<Puzzle>,      // du départ au but, inclus
    pub moves: usize,           // nb de coups = path.len() - 1
    pub time_complexity: usize, // nb d'états sélectionnés (sortis de la file)
    pub size_complexity: usize, // max d'états gardés en mémoire en même temps
}

// Le score qui décide quel état on explore en premier (le plus petit d'abord).
fn score(mode: &Mode, g: u32, h: u32) -> u32 {
    match mode {
        Mode::AStar => g + h,
        Mode::GreedySearches => h,
        Mode::UniformCost => g,
    }
}

pub fn solve(start: &Puzzle, goal: &[u16], mode: &Mode, heuristic: Option<&Heuristic>) -> Option<Solution> {
    let goal_pos = goal_positions(goal);
    // Pas d'heuristique (uniform-cost) : h vaut toujours 0.
    let h_of = |p: &Puzzle| heuristic.map_or(0, |kind| evaluate(kind, p, &goal_pos));

    // Tous les états rencontrés. On les désigne par leur indice dans ce Vec.
    let mut nodes: Vec<Node> = Vec::new();
    // Grille -> indice dans `nodes`, pour savoir vite si on a déjà vu un état.
    let mut index: HashMap<Vec<u16>, usize> = HashMap::new();
    // File de priorité : Reverse la transforme en "plus petit d'abord".
    // (score, h, indice) : à score égal, on préfère le plus petit h.
    let mut open: BinaryHeap<Reverse<(u32, u32, usize)>> = BinaryHeap::new();

    let h: u32 = h_of(start);
    nodes.push(Node { puzzle: start.clone(), g: 0, h, parent: None, closed: false });
    index.insert(start.tiles.clone(), 0);
    open.push(Reverse((score(mode, 0, h), h, 0)));

    let mut time_complexity = 0;

    while let Some(Reverse((_, _, idx))) = open.pop() {
        // Un même état peut être dans la file plusieurs fois : on ne l'explore qu'une fois.
        if nodes[idx].closed {
            continue;
        }
        nodes[idx].closed = true;
        time_complexity += 1;

        if nodes[idx].puzzle.tiles == goal {
            return Some(build_solution(&nodes, idx, time_complexity));
        }

        let g = nodes[idx].g + 1; // coût pour aller chez un voisin
        for next in nodes[idx].puzzle.neighbors() {
            match index.get(&next.tiles) {
                Some(&j) => {
                    // Déjà vu : on garde seulement si on a trouvé un chemin plus court.
                    if nodes[j].closed || g >= nodes[j].g {
                        continue;
                    }
                    nodes[j].g = g;
                    nodes[j].parent = Some(idx);
                    open.push(Reverse((score(mode, g, nodes[j].h), nodes[j].h, j)));
                }
                None => {
                    // Nouvel état.
                    let h = h_of(&next);
                    let j = nodes.len();
                    index.insert(next.tiles.clone(), j);
                    nodes.push(Node { puzzle: next, g, h, parent: Some(idx), closed: false });
                    open.push(Reverse((score(mode, g, h), h, j)));
                }
            }
        }
    }
    None // file vide sans trouver le but (n'arrive pas si le taquin est soluble)
}

// Remonte les parents depuis le but jusqu'au départ, puis remet dans l'ordre.
fn build_solution(nodes: &[Node], goal_idx: usize, time_complexity: usize) -> Solution {
    let mut path = Vec::new();
    let mut current = Some(goal_idx);
    while let Some(i) = current {
        path.push(nodes[i].puzzle.clone());
        current = nodes[i].parent;
    }
    path.reverse();
    Solution {
        moves: path.len() - 1,
        path,
        time_complexity,
        // On ne supprime jamais d'état : le max en mémoire = tous ceux rencontrés.
        size_complexity: nodes.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goal::goal;

    fn make(tiles: Vec<u16>) -> Puzzle {
        let blank = tiles.iter().position(|&t| t == 0).unwrap();
        Puzzle { size: 3, tiles, blank }
    }

    #[test]
    fn deja_resolu() {
        let g = goal(3).unwrap();
        let s = solve(&make(g.clone()), &g, &Mode::AStar, Some(&Heuristic::Manhattan)).unwrap();
        assert_eq!(s.moves, 0);
        assert_eq!(s.path.len(), 1);
    }

    #[test]
    fn un_coup() {
        let g = goal(3).unwrap();
        let p = make(vec![1, 2, 3, 8, 6, 4, 7, 0, 5]);
        let s = solve(&p, &g, &Mode::AStar, Some(&Heuristic::Manhattan)).unwrap();
        assert_eq!(s.moves, 1);
        assert_eq!(s.path.last().unwrap().tiles, g);
    }

    #[test]
    fn astar_et_uniform_trouvent_le_meme_nombre_de_coups() {
        // A* (heuristique admissible) et uniform-cost donnent tous deux le chemin le plus court.
        let g = goal(3).unwrap();
        let p = make(vec![0, 6, 7, 5, 2, 1, 4, 8, 3]);
        let a = solve(&p, &g, &Mode::AStar, Some(&Heuristic::Manhattan)).unwrap();
        let u = solve(&p, &g, &Mode::UniformCost, None).unwrap();
        assert_eq!(a.moves, u.moves);
        // Mais A* explore beaucoup moins d'états.
        assert!(a.time_complexity < u.time_complexity);
    }

    #[test]
    fn chaque_etape_est_un_seul_coup() {
        let g = goal(3).unwrap();
        let p = make(vec![0, 6, 7, 5, 2, 1, 4, 8, 3]);
        let s = solve(&p, &g, &Mode::GreedySearches, Some(&Heuristic::Manhattan)).unwrap();
        for pair in s.path.windows(2) {
            assert!(pair[0].neighbors().contains(&pair[1]));
        }
        assert_eq!(s.path.last().unwrap().tiles, g);
    }
}
