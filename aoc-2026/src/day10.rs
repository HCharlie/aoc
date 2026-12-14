use anyhow::{ensure, Context, Result};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

struct Region {
    start: Vec<usize>,
    moves: Vec<[usize; 4]>,
    distances: Vec<usize>,
}

impl Region {
    fn parse(input: &str) -> Result<Self> {
        let rows: Vec<_> = input.lines().collect();
        let width = rows.first().context("Empty ice region")?.len() + 2;
        let len = width * (rows.len() + 2);
        let mut tiles = vec![b'#'; len];
        let mut start = Vec::new();
        let mut shelters = Vec::new();
        for (y, row) in rows.iter().enumerate() {
            ensure!(row.len() + 2 == width, "Expected a rectangular ice region");
            for (x, tile) in row.bytes().enumerate() {
                let index = (y + 1) * width + x + 1;
                tiles[index] = tile;
                match tile {
                    b'@' => start.push(index),
                    b'S' => shelters.push(index),
                    b'.' | b'#' => (),
                    _ => anyhow::bail!("Invalid ice tile"),
                }
            }
        }
        let mut moves = vec![[0; 4]; len];
        for (index, _) in tiles.iter().enumerate().filter(|&(_, &tile)| tile != b'#') {
            moves[index] = [index - width, index + 1, index + width, index - 1].map(|next| {
                if tiles[next] == b'#' {
                    index
                } else {
                    next
                }
            });
        }

        let mut distances = vec![usize::MAX; len];
        let mut assigned = 0;
        // The input has one robot and one shelter in each enclosed maze.
        for shelter in shelters {
            ensure!(
                distances[shelter] == usize::MAX,
                "Multiple shelters in one maze"
            );
            distances[shelter] = 0;
            let mut queue = VecDeque::from([shelter]);
            let mut robots = 0;
            while let Some(index) = queue.pop_front() {
                robots += usize::from(tiles[index] == b'@');
                for next in moves[index] {
                    if distances[next] == usize::MAX {
                        distances[next] = distances[index] + 1;
                        queue.push_back(next);
                    }
                }
            }
            ensure!(robots == 1, "Expected one robot per maze");
            assigned += robots;
        }
        ensure!(
            assigned == start.len() && !start.is_empty(),
            "Every robot needs a reachable shelter"
        );
        Ok(Self {
            start,
            moves,
            distances,
        })
    }

    fn broadcast_distance(&self) -> Result<usize> {
        let remaining =
            |state: &[usize]| state.iter().map(|&i| self.distances[i]).max().unwrap_or(0);
        let mut best = HashMap::from([(self.start.clone(), 0)]);
        let mut queue =
            BinaryHeap::from([(Reverse(remaining(&self.start)), 0, self.start.clone())]);
        while let Some((_, steps, state)) = queue.pop() {
            if steps > best[&state] {
                continue;
            }
            if remaining(&state) == 0 {
                return Ok(steps);
            }
            for direction in 0..4 {
                let next: Vec<_> = state.iter().map(|&i| self.moves[i][direction]).collect();
                let next_steps = steps + 1;
                let old = best.entry(next.clone()).or_insert(usize::MAX);
                if next_steps < *old {
                    *old = next_steps;
                    // A broadcast can reduce the farthest robot's distance by at most one.
                    queue.push((Reverse(next_steps + remaining(&next)), next_steps, next));
                }
            }
        }
        anyhow::bail!("No broadcast brings every robot to its shelter")
    }
}

pub fn p1(input_text: &str) -> Result<u128> {
    input_text
        .split("\n\n")
        .map(|group| {
            let region = Region::parse(group)?;
            Ok(region
                .start
                .iter()
                .map(|&i| region.distances[i] as u128)
                .sum::<u128>())
        })
        .product()
}

pub fn p2(input_text: &str) -> Result<u128> {
    input_text
        .split("\n\n")
        .map(|group| Ok(Region::parse(group)?.broadcast_distance()? as u128))
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn robots_can_be_held_in_place_by_walls() -> Result<()> {
        let input = "#######\n#@S#S@#\n#######";
        assert_eq!(p1(input)?, 2);
        assert!(p2(input).is_err());
        assert_eq!(p2("#########\n#@S#@.S##\n#########")?, 2);
        Ok(())
    }
}
