pub fn goal(size: u16) -> Result<Vec<u16>, String> {
    if size < 3 || size > 255 {
        return Err(format!(
            "Taille de grille invalide : {} (attendu un entier >= 3 et <= 255)",
            size
        ));
    }

    let size_idx = size as usize;
    let total = size_idx * size_idx;
    let mut grid = vec![0_u16; total];

    let mut top: usize = 0;
    let mut bottom: usize = size_idx - 1;
    let mut left: usize = 0;
    let mut right: usize = size_idx - 1;

    let mut value: u16 = 1;
    let max_tile = (total - 1) as u16;

    while top <= bottom && left <= right && value <= max_tile {
        for col in left..=right {
            if value > max_tile {
                break;
            }
            grid[top * size_idx + col] = value;
            value += 1;
        }
        top += 1;

        for row in top..=bottom {
            if value > max_tile {
                break;
            }
            grid[row * size_idx + right] = value;
            value += 1;
        }
        if right == 0 {
            break;
        }
        right -= 1;

        for col in (left..=right).rev() {
            if value > max_tile {
                break;
            }
            grid[bottom * size_idx + col] = value;
            value += 1;
        }
        if bottom == 0 {
            break;
        }
        bottom -= 1;

        for row in (top..=bottom).rev() {
            if value > max_tile {
                break;
            }
            grid[row * size_idx + left] = value;
            value += 1;
        }
        left += 1;
    }

    Ok(grid)
}
