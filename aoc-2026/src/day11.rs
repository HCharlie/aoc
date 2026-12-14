use anyhow::{bail, Result};

#[derive(Clone, Copy)]
enum Operation {
    Add(i128),
    Reflect(i128),
}

#[derive(Clone, Copy)]
enum Condition {
    Always,
    LessThan(i128),
    GreaterThan(i128),
}

type Range = (i128, i128);

fn parse(input_text: &str) -> Result<Vec<(Operation, Condition)>> {
    input_text
        .lines()
        .map(|line| {
            let (expression, condition) = line
                .split_once(" if ")
                .map_or((line, None), |(expr, condition)| (expr, Some(condition)));
            let words: Vec<_> = expression.split_whitespace().collect();
            let operation = match words.as_slice() {
                ["acc", "=", "acc", "+", value] => Operation::Add(value.parse()?),
                ["acc", "=", value, "-", "acc"] => Operation::Reflect(value.parse()?),
                _ => bail!("Invalid accumulator instruction: {line}"),
            };
            let condition = match condition {
                None => Condition::Always,
                Some(condition) => {
                    let words: Vec<_> = condition.split_whitespace().collect();
                    match words.as_slice() {
                        ["acc", "<", bound] => Condition::LessThan(bound.parse()?),
                        ["acc", ">", bound] => Condition::GreaterThan(bound.parse()?),
                        _ => bail!("Invalid accumulator condition: {line}"),
                    }
                }
            };
            Ok((operation, condition))
        })
        .collect()
}

pub fn p1(input_text: &str) -> Result<i128> {
    let mut value = 2026;
    for (operation, condition) in parse(input_text)? {
        let applies = match condition {
            Condition::Always => true,
            Condition::LessThan(bound) => value < bound,
            Condition::GreaterThan(bound) => value > bound,
        };
        if applies {
            value = match operation {
                Operation::Add(delta) => value + delta,
                Operation::Reflect(origin) => origin - value,
            };
        }
    }
    Ok(value)
}

fn push_intersection(ranges: &mut Vec<Range>, (lo, hi): Range, bounds: Range) {
    let (lo, hi) = (lo.max(bounds.0), hi.min(bounds.1));
    if lo <= hi {
        ranges.push((lo, hi));
    }
}

pub fn p2(input_text: &str) -> Result<i128> {
    let mut ranges: Vec<Range> = vec![(2026, 2026)];
    for (operation, condition) in parse(input_text)?.into_iter().rev() {
        let mut candidates = Vec::new();
        for (lo, hi) in ranges.drain(..) {
            let before = match operation {
                Operation::Add(delta) => (lo - delta, hi - delta),
                Operation::Reflect(origin) => (origin - hi, origin - lo),
            };
            // The original value must satisfy the condition on the branch that ran.
            match condition {
                Condition::Always => candidates.push(before),
                Condition::LessThan(bound) => {
                    push_intersection(&mut candidates, before, (i128::MIN, bound - 1));
                    push_intersection(&mut candidates, (lo, hi), (bound, i128::MAX));
                }
                Condition::GreaterThan(bound) => {
                    push_intersection(&mut candidates, before, (bound + 1, i128::MAX));
                    push_intersection(&mut candidates, (lo, hi), (i128::MIN, bound));
                }
            }
        }
        candidates.sort_unstable();
        for (lo, hi) in candidates {
            match ranges.last_mut() {
                Some((_, end)) if lo <= end.saturating_add(1) => *end = (*end).max(hi),
                _ => ranges.push((lo, hi)),
            }
        }
    }
    Ok(ranges.into_iter().map(|(lo, hi)| hi - lo + 1).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverses_both_sides_of_strict_conditionals() -> Result<()> {
        assert_eq!(p1("acc = acc + 10\nacc = 4100 - acc if acc > 2026")?, 2064);
        assert_eq!(p2("acc = 4052 - acc if acc < 2026")?, 1);
        assert_eq!(p2("acc = acc + 10 if acc < 2026")?, 2);
        Ok(())
    }
}
