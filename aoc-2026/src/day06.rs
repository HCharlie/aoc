use anyhow::{bail, ensure, Context, Result};
use std::collections::{hash_map::Entry, HashMap, VecDeque};

type Point = (i64, i64);
type Graph = HashMap<u64, Vec<u64>>;

fn distances(graph: &Graph, start: u64) -> HashMap<u64, i64> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some((id, distance)) = queue.pop_front() {
        for &neighbor in &graph[&id] {
            if let Entry::Vacant(entry) = distances.entry(neighbor) {
                entry.insert(distance + 1);
                queue.push_back((neighbor, distance + 1));
            }
        }
    }
    distances
}

fn map_lights(input_text: &str) -> Result<(HashMap<u64, Point>, i64)> {
    let mut graph = Graph::new();
    for line in input_text.lines() {
        let (id, links) = line.split_once('-').context("Missing light connections")?;
        let id = id.parse()?;
        for link in links.split(',') {
            let link = link.parse()?;
            graph.entry(id).or_default().push(link);
            graph.entry(link).or_default().push(id);
        }
    }
    for links in graph.values_mut() {
        links.sort_unstable();
        links.dedup();
    }

    let side = graph.len().isqrt();
    ensure!(
        side > 1 && side * side == graph.len(),
        "Expected a square grid of lights"
    );
    let edge = (side - 1) as i64;
    let corners: Vec<_> = graph
        .iter()
        .filter(|(_, links)| links.len() == 2)
        .map(|(&id, _)| id)
        .collect();
    let &origin = corners.first().context("No corner light found")?;
    let from_origin = distances(&graph, origin);
    ensure!(
        from_origin.len() == graph.len(),
        "Disconnected grid of lights"
    );
    let adjacent = corners
        .into_iter()
        .find(|id| from_origin[id] == edge)
        .context("No adjacent corner found")?;
    let from_adjacent = distances(&graph, adjacent);

    let positions = from_origin
        .into_iter()
        .map(|(id, distance)| {
            // Distances from (0,0) and (edge,0) are x+y and edge-x+y.
            let x = (distance + edge - from_adjacent[&id]) / 2;
            (id, (x, distance - x))
        })
        .collect();
    Ok((positions, edge))
}

fn orient(positions: &HashMap<u64, Point>, anchors: &[(u64, Point)], target: u64) -> Result<Point> {
    let &target = positions.get(&target).context("Target light is missing")?;
    let &(anchor_id, (anchor_x, anchor_y)) = anchors.first().context("No reference light given")?;
    let &anchor = positions
        .get(&anchor_id)
        .context("Reference light is missing")?;
    for swap in [false, true] {
        for flip_x in [false, true] {
            for flip_y in [false, true] {
                let rotate = |(x, y): Point| {
                    let (x, y) = if swap { (y, x) } else { (x, y) };
                    (if flip_x { -x } else { x }, if flip_y { -y } else { y })
                };
                let (x, y) = rotate(anchor);
                let (dx, dy) = (anchor_x - x, anchor_y - y);
                let transform = |point| {
                    let (x, y) = rotate(point);
                    (x + dx, y + dy)
                };
                if anchors
                    .iter()
                    .all(|(id, point)| positions.get(id).copied().map(transform) == Some(*point))
                {
                    return Ok(transform(target));
                }
            }
        }
    }
    bail!("The grid does not match the given light coordinates")
}

pub fn p1(input_text: &str) -> Result<String> {
    let (positions, edge) = map_lights(input_text)?;
    ensure!(edge % 2 == 0, "The grid has no single center light");
    let (id, _) = positions
        .iter()
        .find(|&(_, &point)| point == (edge / 2, edge / 2))
        .context("No center light found")?;
    Ok(id.to_string())
}

pub fn p2(input_text: &str) -> Result<String> {
    let (positions, _) = map_lights(input_text)?;
    let (x, y) = orient(
        &positions,
        &[(1, (47, 30)), (2, (29, 59)), (3, (56, 35))],
        2026,
    )?;
    Ok(format!("{x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconstructs_and_orients_a_grid() -> Result<()> {
        let grid = "1-2,4\n2-3,5\n3-6\n4-5,7\n5-6,8\n6-9\n7-8\n8-9";
        assert_eq!(p1(grid)?, "5");
        let (positions, _) = map_lights(grid)?;
        assert_eq!(
            orient(
                &positions,
                &[(1, (12, 20)), (3, (12, 22)), (7, (10, 20))],
                9
            )?,
            (10, 22)
        );
        Ok(())
    }
}
