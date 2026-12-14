use anyhow::{ensure, Context, Result};

fn password(input_text: &str, extra_offset: u128) -> Result<String> {
    let [seed, start, length]: [&str; 3] = input_text
        .lines()
        .map(|line| {
            line.split_once(": ")
                .map(|(_, value)| value)
                .context("Missing password parameter")
        })
        .collect::<Result<Vec<_>>>()?
        .try_into()
        .ok()
        .context("Expected three password parameters")?;
    let seed: Vec<_> = seed.chars().collect();
    ensure!(
        seed.len() >= 2,
        "Expected a seed at least two characters long"
    );
    let start = u128::from(start.parse::<u64>()?)
        .checked_sub(1)
        .context("Positions start at one")?
        + extra_offset;
    let length = u128::from(length.parse::<u64>()?);
    let seed_len = seed.len() as u128;
    let mut result = String::new();
    for mut index in start..start + length {
        while index >= seed_len {
            let offset = index - seed_len;
            let step = (8 * offset + 1).isqrt().div_ceil(2);
            let block_start = step * (step - 1) / 2;
            // Step n copies source indices n-1 through 2n-2 in reverse order.
            index = 2 * step - 2 - (offset - block_start);
        }
        result.push(seed[index as usize]);
    }
    Ok(result)
}

pub fn p1(input_text: &str) -> Result<String> {
    password(input_text, 0)
}

pub fn p2(input_text: &str) -> Result<String> {
    password(input_text, 100_000_000_000_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_across_appended_blocks() -> Result<()> {
        assert_eq!(
            p1("Seed: abcde\nPassword start: 60\nPassword length: 8")?,
            "dceacbed"
        );
        assert_eq!(
            p2("Seed: aa\nPassword start: 1\nPassword length: 5")?,
            "aaaaa"
        );
        Ok(())
    }
}
