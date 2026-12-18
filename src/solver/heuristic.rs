use crate::puzzle::Puzzle;
use crate::utils::config::Heuristic;

// goal_pos[tuile] = indice où la tuile doit se trouver dans le but.
pub fn goal_positions(goal: &[u16]) -> Vec<usize> {
    let mut pos = vec![0; goal.len()];
    for (idx, &tile) in goal.iter().enumerate() {
        pos[tile as usize] = idx;
    }
    pos
}

// Somme, pour chaque tuile, des lignes + colonnes qui la séparent de sa place.
pub fn manhattan(puzzle: &Puzzle, goal_pos: &[usize]) -> u32 {
    let n = puzzle.size as usize;
    let mut total = 0;
    for (idx, &tile) in puzzle.tiles.iter().enumerate() {
        if tile == 0 {
            continue; // le vide ne compte pas
        }
        let target = goal_pos[tile as usize];
        let d_row = (idx / n).abs_diff(target / n);
        let d_col = (idx % n).abs_diff(target % n);
        total += (d_row + d_col) as u32;
    }
    total
}

// Somme des distances "à vol d'oiseau" (Pythagore).
// Arrondie vers le bas à la fin : reste admissible et donne un entier comme les autres.
pub fn euclidean(puzzle: &Puzzle, goal_pos: &[usize]) -> u32 {
    let n = puzzle.size as usize;
    let mut total = 0.0_f64;
    for (idx, &tile) in puzzle.tiles.iter().enumerate() {
        if tile == 0 {
            continue;
        }
        let target = goal_pos[tile as usize];
        let d_row = (idx / n).abs_diff(target / n) as f64;
        let d_col = (idx % n).abs_diff(target % n) as f64;
        total += (d_row * d_row + d_col * d_col).sqrt();
    }
    total.floor() as u32
}

// Nombre de tuiles qui ne sont pas à leur place.
pub fn tiles(puzzle: &Puzzle, goal_pos: &[usize]) -> u32 {
    let mut count = 0;
    for (idx, &tile) in puzzle.tiles.iter().enumerate() {
        if tile != 0 && goal_pos[tile as usize] != idx {
            count += 1;
        }
    }
    count
}

pub fn evaluate(kind: &Heuristic, puzzle: &Puzzle, goal_pos: &[usize]) -> u32 {
    match kind {
        Heuristic::Manhattan => manhattan(puzzle, goal_pos),
        Heuristic::Euclidean => euclidean(puzzle, goal_pos),
        Heuristic::Tiles => tiles(puzzle, goal_pos),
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

    fn goal_pos_3() -> Vec<usize> {
        goal_positions(&goal(3).unwrap())
    }

    #[test]
    fn goal_positions_3x3() {
        // But : 1 2 3 / 8 0 4 / 7 6 5
        assert_eq!(goal_pos_3(), vec![4, 0, 1, 2, 5, 8, 7, 6, 3]);
    }

    #[test]
    fn le_but_vaut_zero() {
        let gp = goal_pos_3();
        let p = make(goal(3).unwrap());
        assert_eq!(manhattan(&p, &gp), 0);
        assert_eq!(euclidean(&p, &gp), 0);
        assert_eq!(tiles(&p, &gp), 0);
    }

    #[test]
    fn un_coup_du_but() {
        // Le 6 est monté au centre : une seule tuile décalée d'une case.
        let gp = goal_pos_3();
        let p = make(vec![1, 2, 3, 8, 6, 4, 7, 0, 5]);
        assert_eq!(manhattan(&p, &gp), 1);
        assert_eq!(euclidean(&p, &gp), 1);
        assert_eq!(tiles(&p, &gp), 1);
    }

    #[test]
    fn coins_echanges() {
        // 1 et 5 échangés (coins opposés) : chacun à 2 lignes + 2 colonnes.
        let gp = goal_pos_3();
        let p = make(vec![5, 2, 3, 8, 0, 4, 7, 6, 1]);
        assert_eq!(manhattan(&p, &gp), 8); // 4 + 4
        assert_eq!(euclidean(&p, &gp), 5); // 2.83 + 2.83 = 5.66 -> 5
        assert_eq!(tiles(&p, &gp), 2);
        assert_eq!(evaluate(&Heuristic::Manhattan, &p, &gp), 8);
        assert_eq!(evaluate(&Heuristic::Tiles, &p, &gp), 2);
    }

    #[test]
    fn le_vide_est_ignore() {
        // Seul le 0 bouge (avec le 8) : le 8 compte, le 0 non.
        let gp = goal_pos_3();
        let p = make(vec![1, 2, 3, 0, 8, 4, 7, 6, 5]);
        assert_eq!(manhattan(&p, &gp), 1);
        assert_eq!(tiles(&p, &gp), 1);
    }
}
