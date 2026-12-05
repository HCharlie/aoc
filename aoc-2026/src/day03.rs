use anyhow::{bail, Result};
use std::collections::HashSet;

fn count_squares(input_text: &str, allow_tilt: bool) -> Result<usize> {
    let mut trees = Vec::new();
    for (y, row) in input_text.lines().enumerate() {
        for (x, cell) in row.bytes().enumerate() {
            match cell {
                b'#' => trees.push((x as i64, y as i64)),
                b'.' => (),
                _ => bail!("Invalid map cell at row {}, column {}", y + 1, x + 1),
            }
        }
    }

    let occupied: HashSet<_> = trees.iter().copied().collect();
    let mut count = 0;
    // Each square has one rightward edge from its topmost corner, taking the
    // left corner when two corners share the top row.
    for (index, &(x, y)) in trees.iter().enumerate() {
        for &(next_x, next_y) in &trees[index + 1..] {
            let dy = next_y - y;
            if !allow_tilt && dy != 0 {
                break;
            }
            let dx = next_x - x;
            if dx <= 0 {
                continue;
            }

            // Rotate the edge (dx, dy) by 90 degrees to find the opposite edge.
            if occupied.contains(&(x - dy, y + dx))
                && occupied.contains(&(next_x - dy, next_y + dx))
            {
                count += 1;
            }
        }
    }
    Ok(count)
}

pub fn p1(input_text: &str) -> Result<usize> {
    count_squares(input_text, false)
}

pub fn p2(input_text: &str) -> Result<usize> {
    count_squares(input_text, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aligned_and_tilted_squares_count_once() -> Result<()> {
        let dense = "###\n###\n###";
        assert_eq!(p1(dense)?, 5);
        assert_eq!(p2(dense)?, 6);

        let tilted = "...#..\n......\n#.....\n.....#\n......\n..#...";
        assert_eq!(p1(tilted)?, 0);
        assert_eq!(p2(tilted)?, 1);
        Ok(())
    }
}
