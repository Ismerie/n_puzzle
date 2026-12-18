pub mod heuristic;

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use crate::puzzle::Puzzle;
use crate::utils::config::{Heuristic, Mode};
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

// Ce qu'il advient d'un voisin quand on explore un état.
pub enum NeighborStatus {
    New,          // jamais vu : ajouté à la file
    Closed,       // déjà exploré : ignoré
    NotBetter,    // déjà dans la file avec un chemin aussi court : ignoré
    Shorter,      // déjà dans la file, mais on a trouvé plus court : mis à jour
}

pub struct NeighborInfo {
    pub puzzle: Puzzle,
    pub g: u32,
    pub h: u32,
    pub status: NeighborStatus,
}

// Une étape de la recherche, pour le mode pas à pas (--step).
pub struct Step<'a> {
    pub puzzle: &'a Puzzle, // état qu'on vient de sortir de la file
    pub g: u32,
    pub h: u32,
    pub explored: usize,           // états explorés jusqu'ici
    pub in_memory: usize,          // états rencontrés (gardés en mémoire)
    pub neighbors: Vec<NeighborInfo>,
    pub next_scores: Vec<u32>,     // les plus petits scores de la file, dans l'ordre
    pub open_len: usize,           // nb d'états qui attendent dans la file
    pub is_goal: bool,
}

// Nb de scores de la file montrés à chaque étape.
const SHOWN_SCORES: usize = 8;

// Le score qui décide quel état on explore en premier (le plus petit d'abord).
pub fn score(mode: &Mode, g: u32, h: u32) -> u32 {
    match mode {
        Mode::AStar => g + h,
        Mode::GreedySearches => h,
        Mode::UniformCost => g,
    }
}

// `on_step` (mode --step) est appelée à chaque état exploré ; si elle renvoie false,
// on arrête de l'appeler. None = recherche normale, sans rien préparer en plus.
pub fn solve(
    start: &Puzzle,
    goal: &[u16],
    mode: &Mode,
    heuristic: Option<&Heuristic>,
    mut on_step: Option<&mut dyn FnMut(&Step) -> bool>,
) -> Option<Solution> {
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
        let is_goal = nodes[idx].puzzle.tiles == goal;
        let tracing = on_step.is_some(); // on note les voisins seulement en mode --step
        let mut infos = Vec::new();

        if !is_goal {
            let g = nodes[idx].g + 1; // coût pour aller chez un voisin
            for next in nodes[idx].puzzle.neighbors() {
                let (h, status) = match index.get(&next.tiles) {
                    Some(&j) if nodes[j].closed => (nodes[j].h, NeighborStatus::Closed),
                    Some(&j) if g >= nodes[j].g => (nodes[j].h, NeighborStatus::NotBetter),
                    Some(&j) => {
                        // Déjà vu, mais on a trouvé un chemin plus court.
                        nodes[j].g = g;
                        nodes[j].parent = Some(idx);
                        open.push(Reverse((score(mode, g, nodes[j].h), nodes[j].h, j)));
                        (nodes[j].h, NeighborStatus::Shorter)
                    }
                    None => {
                        // Nouvel état.
                        let h = h_of(&next);
                        let j = nodes.len();
                        index.insert(next.tiles.clone(), j);
                        if tracing {
                            infos.push(NeighborInfo { puzzle: next.clone(), g, h, status: NeighborStatus::New });
                        }
                        nodes.push(Node { puzzle: next, g, h, parent: Some(idx), closed: false });
                        open.push(Reverse((score(mode, g, h), h, j)));
                        continue;
                    }
                };
                if tracing {
                    infos.push(NeighborInfo { puzzle: next, g, h, status });
                }
            }
        }

        if let Some(callback) = on_step.as_mut() {
            let (next_scores, open_len) = open_summary(&open, &nodes);
            let step = Step {
                puzzle: &nodes[idx].puzzle,
                g: nodes[idx].g,
                h: nodes[idx].h,
                explored: time_complexity,
                in_memory: nodes.len(),
                neighbors: infos,
                next_scores,
                open_len,
                is_goal,
            };
            if !callback(&step) {
                on_step = None; // l'utilisateur a tapé q : on finit sans pas à pas
            }
        }

        if is_goal {
            return Some(build_solution(&nodes, idx, time_complexity));
        }
    }
    None // file vide sans trouver le but (n'arrive pas si le taquin est soluble)
}

// Les plus petits scores de la file et sa taille, sans les états déjà explorés
// (un état peut y être en double). Seulement pour --step.
fn open_summary(open: &BinaryHeap<Reverse<(u32, u32, usize)>>, nodes: &[Node]) -> (Vec<u32>, usize) {
    let mut entries: Vec<_> = open.iter().map(|Reverse(e)| *e).filter(|e| !nodes[e.2].closed).collect();
    entries.sort();
    let scores = entries.iter().take(SHOWN_SCORES).map(|e| e.0).collect();
    (scores, entries.len())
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
        let s = solve(&make(g.clone()), &g, &Mode::AStar, Some(&Heuristic::Manhattan), None).unwrap();
        assert_eq!(s.moves, 0);
        assert_eq!(s.path.len(), 1);
    }

    #[test]
    fn un_coup() {
        let g = goal(3).unwrap();
        let p = make(vec![1, 2, 3, 8, 6, 4, 7, 0, 5]);
        let s = solve(&p, &g, &Mode::AStar, Some(&Heuristic::Manhattan), None).unwrap();
        assert_eq!(s.moves, 1);
        assert_eq!(s.path.last().unwrap().tiles, g);
    }

    #[test]
    fn astar_et_uniform_trouvent_le_meme_nombre_de_coups() {
        // A* (heuristique admissible) et uniform-cost donnent tous deux le chemin le plus court.
        let g = goal(3).unwrap();
        let p = make(vec![0, 6, 7, 5, 2, 1, 4, 8, 3]);
        let a = solve(&p, &g, &Mode::AStar, Some(&Heuristic::Manhattan), None).unwrap();
        let u = solve(&p, &g, &Mode::UniformCost, None, None).unwrap();
        assert_eq!(a.moves, u.moves);
        // Mais A* explore beaucoup moins d'états.
        assert!(a.time_complexity < u.time_complexity);
    }

    #[test]
    fn chaque_etape_est_un_seul_coup() {
        let g = goal(3).unwrap();
        let p = make(vec![0, 6, 7, 5, 2, 1, 4, 8, 3]);
        let s = solve(&p, &g, &Mode::GreedySearches, Some(&Heuristic::Manhattan), None).unwrap();
        for pair in s.path.windows(2) {
            assert!(pair[0].neighbors().contains(&pair[1]));
        }
        assert_eq!(s.path.last().unwrap().tiles, g);
    }
}
