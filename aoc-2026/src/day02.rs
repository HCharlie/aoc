use anyhow::{Context, Result};

const WAYPOINTS: &[u8] = b"roygbv";

fn waypoint_index(waypoint: u8) -> Result<usize> {
    WAYPOINTS
        .iter()
        .position(|&color| color == waypoint)
        .with_context(|| format!("Invalid waypoint: {:?}", char::from(waypoint)))
}

pub fn p1(input_text: &str) -> Result<usize> {
    let cycle_len = WAYPOINTS.len();
    let mut current = 0;
    let mut distance = 0;
    for waypoint in input_text.trim().bytes() {
        let next = waypoint_index(waypoint)?;
        // Find the next occurrence, so repeating a color takes a full lap.
        distance += (next + cycle_len - current - 1) % cycle_len + 1;
        current = next;
    }
    Ok(distance)
}

pub fn p2(input_text: &str) -> Result<usize> {
    let program = input_text.trim();
    let cycle_len = WAYPOINTS.len();
    let mut furthest_backward = 0;
    for waypoint in program.bytes() {
        let index = waypoint_index(waypoint)?;
        furthest_backward = furthest_backward.max((cycle_len - index) % cycle_len);
    }

    // Each move loses its backward distance from a full lap. Visiting colors
    // in backward order makes those losses sum to the furthest required color.
    Ok(program.len() * cycle_len - furthest_backward)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_waypoints_and_missing_colors() -> Result<()> {
        assert_eq!(p1("bbr\n")?, 12);
        assert_eq!(p2("bbr\n")?, 16);
        Ok(())
    }
}
