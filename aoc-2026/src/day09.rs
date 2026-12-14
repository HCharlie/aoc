use anyhow::{bail, ensure, Context, Result};

const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;
const UNKNOWN: u8 = UP | RIGHT | DOWN | LEFT;
const VERTICAL: u8 = UP | DOWN;
const HORIZONTAL: u8 = LEFT | RIGHT;
const DOWN_RIGHT: u8 = DOWN | RIGHT;
const DOWN_LEFT: u8 = DOWN | LEFT;
const UP_RIGHT: u8 = UP | RIGHT;
const UP_LEFT: u8 = UP | LEFT;

enum Change {
    Possible(usize, u8),
    Required(usize, u8),
    Join {
        parent: usize,
        child: usize,
        old_size: usize,
    },
}

struct Board {
    width: usize,
    cells: Vec<usize>,
    possible: Vec<u8>,
    required: Vec<u8>,
    single_loop: bool,
    parent: Vec<usize>,
    size: Vec<usize>,
    history: Vec<Change>,
}

fn neighbor(index: usize, direction: usize, width: usize) -> usize {
    [index - width, index + 1, index + width, index - 1][direction]
}

impl Board {
    fn parse(input_text: &str, single_loop: bool) -> Result<Self> {
        let rows: Vec<_> = input_text.lines().collect();
        let width = rows.first().context("Empty circuit board")?.len() + 2;
        let len = width * (rows.len() + 2);
        let mut tiles = vec![0; len];
        let mut cells = Vec::new();
        for (y, row) in rows.iter().enumerate() {
            ensure!(
                row.len() + 2 == width,
                "Expected a rectangular circuit board"
            );
            for (x, tile) in row.bytes().enumerate() {
                let index = (y + 1) * width + x + 1;
                tiles[index] = match tile {
                    b'#' => continue,
                    b'.' => UNKNOWN,
                    b'|' => VERTICAL,
                    b'-' => HORIZONTAL,
                    b'F' => DOWN_RIGHT,
                    b'7' => DOWN_LEFT,
                    b'L' => UP_RIGHT,
                    b'J' => UP_LEFT,
                    _ => bail!("Invalid circuit tile"),
                };
                cells.push(index);
            }
        }

        let mut possible = vec![0; len];
        for &index in &cells {
            for direction in 0..4 {
                let bit = 1 << direction;
                let opposite = 1 << ((direction + 2) % 4);
                if tiles[index] & bit != 0
                    && tiles[neighbor(index, direction, width)] & opposite != 0
                {
                    possible[index] |= bit;
                }
            }
            ensure!(
                tiles[index] == UNKNOWN || tiles[index] == possible[index],
                "A known trace has an incompatible neighbor"
            );
        }
        let mut queue = cells.clone();
        let mut board = Self {
            width,
            cells,
            possible,
            required: vec![0; len],
            single_loop,
            parent: (0..len).collect(),
            size: vec![1; len],
            history: Vec::new(),
        };
        ensure!(board.propagate(&mut queue), "Conflicting circuit traces");
        board.history.clear();
        Ok(board)
    }

    fn root(&self, mut index: usize) -> usize {
        while self.parent[index] != index {
            index = self.parent[index];
        }
        index
    }

    fn join(&mut self, a: usize, b: usize) -> bool {
        let (mut a, mut b) = (self.root(a), self.root(b));
        if a == b {
            // A closed path cannot attach to any more traces.
            return self.size[a] == self.cells.len();
        }
        if self.size[a] < self.size[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.history.push(Change::Join {
            parent: a,
            child: b,
            old_size: self.size[a],
        });
        self.parent[b] = a;
        self.size[a] += self.size[b];
        true
    }

    fn set_edge(
        &mut self,
        index: usize,
        direction: usize,
        included: bool,
        queue: &mut Vec<usize>,
    ) -> bool {
        let other = neighbor(index, direction, self.width);
        if included && self.single_loop && !self.join(index, other) {
            return false;
        }
        for (index, direction) in [(index, direction), (other, (direction + 2) % 4)] {
            let bit = 1 << direction;
            if included {
                self.history
                    .push(Change::Required(index, self.required[index]));
                self.required[index] |= bit;
            } else {
                self.history
                    .push(Change::Possible(index, self.possible[index]));
                self.possible[index] &= !bit;
            }
            queue.push(index);
        }
        true
    }

    fn propagate(&mut self, queue: &mut Vec<usize>) -> bool {
        while let Some(index) = queue.pop() {
            let available = self.possible[index].count_ones();
            let chosen = self.required[index].count_ones();
            if available < 2 || chosen > 2 {
                return false;
            }
            if chosen == 2 || available == 2 {
                let undecided = self.possible[index] & !self.required[index];
                for direction in 0..4 {
                    if undecided & (1 << direction) != 0
                        && !self.set_edge(index, direction, available == 2, queue)
                    {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn rollback(&mut self, checkpoint: usize) {
        for change in self.history.drain(checkpoint..).rev() {
            match change {
                Change::Possible(index, old) => self.possible[index] = old,
                Change::Required(index, old) => self.required[index] = old,
                Change::Join {
                    parent,
                    child,
                    old_size,
                } => {
                    self.parent[child] = child;
                    self.size[parent] = old_size;
                }
            }
        }
    }

    fn finish(&mut self, candidates: &[usize]) -> bool {
        let Some(index) = candidates
            .iter()
            .copied()
            .filter(|&i| self.required[i] != self.possible[i])
            .min_by_key(|&i| (self.possible[i] & !self.required[i]).count_ones())
        else {
            return true;
        };
        let direction = (self.possible[index] & !self.required[index]).trailing_zeros() as usize;
        let checkpoint = self.history.len();
        for included in [true, false] {
            let mut queue = Vec::new();
            if self.set_edge(index, direction, included, &mut queue)
                && self.propagate(&mut queue)
                && self.finish(candidates)
            {
                return true;
            }
            self.rollback(checkpoint);
        }
        false
    }

    fn print_time(&self) -> u64 {
        self.cells
            .iter()
            .map(|&index| {
                let base = match self.required[index] {
                    VERTICAL => 2,
                    HORIZONTAL => 3,
                    DOWN_RIGHT => 5,
                    DOWN_LEFT => 7,
                    UP_RIGHT => 11,
                    UP_LEFT => 13,
                    _ => 0,
                };
                let (x, y) = (index % self.width - 1, index / self.width - 1);
                base * (1 + y as u64 + 1000 * x as u64)
            })
            .sum()
    }
}

pub fn p1(input_text: &str) -> Result<u64> {
    Ok(Board::parse(input_text, false)?.print_time())
}

pub fn p2(input_text: &str) -> Result<u64> {
    let mut board = Board::parse(input_text, true)?;
    let candidates: Vec<_> = board
        .cells
        .iter()
        .copied()
        .filter(|&i| board.required[i] != board.possible[i])
        .collect();
    ensure!(
        board.finish(&candidates),
        "No single loop completes the circuit"
    );
    Ok(board.print_time())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deduces_traces_and_completes_a_single_loop() -> Result<()> {
        let input = "...#..\n......\nF...F.\nL..7..\n......\n...#..";
        assert_eq!(p1(input)?, 290521);
        assert_eq!(p2(input)?, 662985);
        assert_eq!(p1("..\n..")?, p2("..\n..")?);
        Ok(())
    }
}
