use anyhow::{ensure, Context, Result};
use std::collections::HashMap;

fn inventory_product(input_text: &str, most_common: bool) -> Result<u64> {
    let mut frequencies = HashMap::new();
    for id in input_text.split_whitespace() {
        let id = id.parse::<u64>()?;
        *frequencies.entry(id).or_insert(0) += 1;
    }

    let mut ranked: Vec<_> = frequencies
        .into_iter()
        .map(|(id, count)| (count, id))
        .collect();
    ranked.sort_unstable();
    if most_common {
        ranked.reverse();
    }

    ensure!(ranked.len() >= 3, "Expected at least three distinct IDs");
    if let Some(&(count, _)) = ranked.get(3) {
        ensure!(ranked[2].0 != count, "Frequency tie at third place");
    }

    ranked.iter().take(3).try_fold(1_u64, |product, &(_, id)| {
        product.checked_mul(id).context("ID product overflow")
    })
}

pub fn p1(input_text: &str) -> Result<u64> {
    inventory_product(input_text, true)
}

pub fn p2(input_text: &str) -> Result<u64> {
    inventory_product(input_text, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ids_with_the_same_frequency_count() -> Result<()> {
        let input = "10\n10\n10\n20\n20\n30\n30\n40";
        assert_eq!(p1(input)?, 6_000);
        assert_eq!(p2(input)?, 24_000);
        Ok(())
    }
}
