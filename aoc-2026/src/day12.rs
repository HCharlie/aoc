use anyhow::{bail, ensure, Context, Result};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

const NORTH: usize = 0;
const EAST: usize = 1;
const SOUTH: usize = 2;
const WEST: usize = 3;
const UNREACHABLE: u64 = u64::MAX;
type Costs = [[u64; 4]; 4];

struct Room {
    layout: Vec<u8>,
    floor: Vec<u8>,
    side: usize,
}

fn parse(input_text: &str) -> Result<HashMap<u8, Room>> {
    input_text
        .split("Room \"")
        .filter(|section| !section.trim().is_empty())
        .map(|section| {
            let (name, body) = section.split_once("\":").context("Invalid room label")?;
            let [name] = name.as_bytes() else {
                bail!("Expected a single-character room label");
            };
            let rows: Vec<_> = body.lines().filter(|line| !line.is_empty()).collect();
            let side = rows.first().context("Missing room schematic")?.len();
            ensure!(
                side >= 3
                    && side % 2 == 1
                    && rows.len() == 2 * side
                    && rows.iter().all(|row| row.len() == side),
                "Expected two odd-sized square schematics for room {}",
                char::from(*name)
            );
            let layout = rows[..side].iter().flat_map(|row| row.bytes()).collect();
            let floor = rows[side..].iter().flat_map(|row| row.bytes()).collect();
            Ok((
                *name,
                Room {
                    layout,
                    floor,
                    side,
                },
            ))
        })
        .collect()
}

fn boundary_tiles(side: usize, offset: usize) -> [usize; 4] {
    [
        offset,
        offset * side + side - 1,
        (side - 1) * side + offset,
        offset * side,
    ]
}

fn neighbors(tile: usize, side: usize) -> [Option<usize>; 4] {
    let (x, y) = (tile % side, tile / side);
    [
        y.checked_sub(1).map(|row| row * side + x),
        (x + 1 < side).then_some(tile + 1),
        (y + 1 < side).then_some(tile + side),
        x.checked_sub(1).map(|col| y * side + col),
    ]
}

impl Room {
    fn floor_costs(&self) -> Result<Costs> {
        let doors = boundary_tiles(self.side, self.side / 2);
        for offset in 0..self.side {
            let expected = if offset == self.side / 2 { b'.' } else { b'#' };
            ensure!(
                boundary_tiles(self.side, offset)
                    .into_iter()
                    .all(|tile| self.floor[tile] == expected),
                "Expected one centered doorway on each wall"
            );
        }
        let mut costs = [[UNREACHABLE; 4]; 4];
        for (from, start) in doors.into_iter().enumerate() {
            let mut distance = vec![UNREACHABLE; self.floor.len()];
            distance[start] = 0;
            let mut queue = VecDeque::from([start]);
            while let Some(tile) = queue.pop_front() {
                for next in neighbors(tile, self.side).into_iter().flatten() {
                    if self.floor[next] == b'.' && distance[next] == UNREACHABLE {
                        distance[next] = distance[tile] + 1;
                        queue.push_back(next);
                    }
                }
            }
            costs[from] = doors.map(|door| distance[door]);
        }
        Ok(costs)
    }

    fn expanded_costs(&self, children: &HashMap<u8, Costs>) -> Result<Costs> {
        let mut graph = vec![Vec::new(); self.layout.len() * 4];
        for (tile, name) in self.layout.iter().enumerate() {
            let costs = children.get(name).context("Missing child room schematic")?;
            let adjacent = neighbors(tile, self.side);
            for (from, distances) in costs.iter().enumerate() {
                let edges = &mut graph[tile * 4 + from];
                for (to, &distance) in distances.iter().enumerate() {
                    if from != to && distance != UNREACHABLE {
                        edges.push((tile * 4 + to, distance));
                    }
                }
                if let Some(next) = adjacent[from] {
                    edges.push((next * 4 + (from + 2) % 4, 1));
                }
            }
        }

        let doors = boundary_tiles(self.side, self.side / 2);
        let doors = [
            doors[NORTH] * 4 + NORTH,
            doors[EAST] * 4 + EAST,
            doors[SOUTH] * 4 + SOUTH,
            doors[WEST] * 4 + WEST,
        ];
        let mut exterior = vec![false; graph.len()];
        let mut dead_end_candidates = Vec::new();
        for offset in 0..self.side {
            for (direction, tile) in boundary_tiles(self.side, offset).into_iter().enumerate() {
                let port = tile * 4 + direction;
                exterior[port] = true;
                if offset != self.side / 2 {
                    dead_end_candidates.push(port);
                }
            }
        }

        // Off-center entrances are dead ends only if they cannot reach any
        // other exterior doorway. Check this before collapsing the room.
        let mut seen = vec![false; graph.len()];
        for start in dead_end_candidates {
            let mut stack = vec![start];
            seen[start] = true;
            while let Some(node) = stack.pop() {
                for &(next, _) in &graph[node] {
                    if !seen[next] {
                        ensure!(
                            !exterior[next],
                            "An off-center room doorway is not a dead end"
                        );
                        seen[next] = true;
                        stack.push(next);
                    }
                }
            }
        }

        let mut costs = [[UNREACHABLE; 4]; 4];
        for (from, start) in doors.into_iter().enumerate() {
            let mut distances = vec![UNREACHABLE; graph.len()];
            distances[start] = 0;
            let mut queue = BinaryHeap::from([Reverse((0, start))]);
            while let Some(Reverse((distance, node))) = queue.pop() {
                if distance != distances[node] {
                    continue;
                }
                for &(next, cost) in &graph[node] {
                    let next_distance = distance + cost;
                    if next_distance < distances[next] {
                        distances[next] = next_distance;
                        queue.push(Reverse((next_distance, next)));
                    }
                }
            }
            costs[from] = doors.map(|door| distances[door]);
        }
        Ok(costs)
    }
}

fn shortest_crossing(input_text: &str, levels: usize) -> Result<u64> {
    let rooms = parse(input_text)?;
    let mut costs = rooms
        .iter()
        .map(|(&id, room)| Ok((id, room.floor_costs()?)))
        .collect::<Result<HashMap<_, _>>>()?;
    for _ in 0..levels {
        costs = rooms
            .iter()
            .map(|(&id, room)| Ok((id, room.expanded_costs(&costs)?)))
            .collect::<Result<_>>()?;
    }
    let distance = costs.get(&b'T').context("Missing workshop room T")?[WEST][EAST];
    ensure!(distance != UNREACHABLE, "No path crosses the workshop");
    Ok(distance)
}

pub fn p1(input_text: &str) -> Result<u64> {
    // The initial recursive deployment is followed by eight expansions.
    shortest_crossing(input_text, 9)
}

pub fn p2(_input_text: &str) -> Result<u64> {
    bail!("The final star is claimed on Advent of Code after completing the other 23 stars")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combines_room_costs_and_counts_doorway_steps() -> Result<()> {
        let input = "Room \"T\":\n\nxTx\nTTT\nxTx\n\n#.#\n...\n#.#\n\nRoom \"x\":\n\nxxx\nxxx\nxxx\n\n#.#\n.#.\n#.#";
        assert_eq!(shortest_crossing(input, 0)?, 2);
        assert_eq!(shortest_crossing(input, 1)?, 8);
        assert_eq!(shortest_crossing(input, 2)?, 26);
        Ok(())
    }
}
