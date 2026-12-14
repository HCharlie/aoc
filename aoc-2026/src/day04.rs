use anyhow::Result;

fn shortest_period(barcode: &[u8]) -> usize {
    let mut pattern = vec![b'?'; barcode.len()];
    'period: for size in 1..barcode.len() {
        pattern[..size].fill(b'?');
        for (index, &color) in barcode.iter().enumerate() {
            if color == b'?' {
                continue;
            }
            let slot = &mut pattern[index % size];
            if *slot != b'?' && *slot != color {
                continue 'period;
            }
            *slot = color;
        }
        return size;
    }
    barcode.len()
}

pub fn p1(input_text: &str) -> Result<usize> {
    Ok(input_text
        .lines()
        .map(|line| shortest_period(line.as_bytes()))
        .sum())
}

pub fn p2(input_text: &str) -> Result<usize> {
    let barcode: Vec<_> = input_text.lines().flat_map(str::bytes).collect();
    Ok(shortest_period(&barcode))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_colors_and_wrapped_lines() -> Result<()> {
        assert_eq!(p1("r?g")?, 3);
        let input = "rg\nbr\n?b";
        assert_eq!(p1(input)?, 5);
        assert_eq!(p2(input)?, 3);
        Ok(())
    }
}
