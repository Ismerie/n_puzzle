// Test de solvabilité : on compare le départ au but (spirale).
// Un coup ne change jamais la "parité" ci-dessous, donc départ et but
// doivent avoir la même, sinon le taquin est insoluble.

use crate::puzzle::Puzzle;

// Nombre de paires (a avant b) avec a > b, en ignorant le 0.
fn count_inversions(tiles: &[u16]) -> usize {
    let values: Vec<u16> = tiles.iter().copied().filter(|&v| v != 0).collect();
    let mut count = 0;
    for i in 0..values.len() {
        for j in (i + 1)..values.len() {
            if values[i] > values[j] {
                count += 1;
            }
        }
    }
    count
}

// Taille impaire : les inversions suffisent.
// Taille paire : on ajoute la ligne du vide (un coup vertical change les deux).
fn parity_value(tiles: &[u16], size: u8) -> usize {
    let inversions = count_inversions(tiles);
    if size % 2 == 1 {
        inversions
    } else {
        let blank = tiles.iter().position(|&v| v == 0).unwrap();
        inversions + blank / (size as usize)
    }
}

pub fn is_solvable(puzzle: &Puzzle, goal: &[u16]) -> bool {
    parity_value(&puzzle.tiles, puzzle.size) % 2 == parity_value(goal, puzzle.size) % 2
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goal::goal;

    fn puzzle(size: usize, tiles: Vec<u16>) -> Puzzle {
        let blank = tiles.iter().position(|&v| v == 0).unwrap();
        Puzzle { size, tiles, blank }
    }

    #[test]
    fn goal_3x3_has_7_inversions() {
        assert_eq!(count_inversions(&goal(3).unwrap()), 7);
    }

    #[test]
    fn goal_is_solvable() {
        for size in 3..8 {
            let g = goal(size).unwrap();
            assert!(is_solvable(&puzzle(size as usize, g.clone()), &g));
        }
    }

    #[test]
    fn swap_two_tiles_makes_unsolvable() {
        for size in 3..8 {
            let g = goal(size).unwrap();
            let mut t = g.clone();
            t.swap(0, 1); // échange les tuiles 1 et 2
            assert!(!is_solvable(&puzzle(size as usize, t), &g));
        }
    }

    #[test]
    fn one_move_stays_solvable() {
        // 3×3 : on déplace le vide vers le haut (échange avec le 2)
        let g = goal(3).unwrap();
        let t = vec![1, 0, 3, 8, 2, 4, 7, 6, 5];
        assert!(is_solvable(&puzzle(3, t), &g));
        // 4×4 : coup vertical aussi
        let g4 = goal(4).unwrap();
        let mut t4 = g4.clone();
        let b = t4.iter().position(|&v| v == 0).unwrap();
        t4.swap(b, b - 4);
        assert!(is_solvable(&puzzle(4, t4), &g4));
    }
}
