use anyhow::{bail, Context, Result};
use std::collections::{HashSet, VecDeque};

enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(char, char),
    Octal,
    Backspace,
}

impl Button {
    fn parse(token: &str) -> Result<Self> {
        let label = token
            .strip_prefix('[')
            .and_then(|token| token.strip_suffix(']'))
            .context("Expected a bracketed button label")?;
        Ok(match label.as_bytes() {
            b"oct" => Self::Octal,
            b"bksp" => Self::Backspace,
            [b'*', digit @ b'0'..=b'9'] => Self::Multiply(u64::from(digit - b'0')),
            [b'/', digit @ b'1'..=b'9'] => Self::Divide(u64::from(digit - b'0')),
            [from @ b'0'..=b'9', b'-', b'>', to @ b'0'..=b'9'] => {
                Self::Replace(char::from(*from), char::from(*to))
            }
            [digit @ b'0'..=b'9'] => Self::Append(u64::from(digit - b'0')),
            _ => bail!("Unknown button label {label:?}"),
        })
    }

    fn press(&self, value: u64) -> Result<u64> {
        Ok(match *self {
            Self::Append(digit) => value * 10 + digit,
            Self::Multiply(factor) => value * factor,
            Self::Divide(divisor) => value / divisor,
            Self::Replace(from, to) => value.to_string().replace(from, &to.to_string()).parse()?,
            Self::Octal => format!("{value:o}").parse()?,
            Self::Backspace => value / 10,
        })
    }
}

fn sum_reachable(input_text: &str, max_presses: Option<usize>, max_value: u64) -> Result<u64> {
    let buttons: Vec<_> = input_text
        .split_whitespace()
        .map(Button::parse)
        .collect::<Result<_>>()?;
    let mut seen = HashSet::from([0]);
    let mut queue = VecDeque::from([(0, 0)]);
    while let Some((value, presses)) = queue.pop_front() {
        if max_presses == Some(presses) {
            continue;
        }
        for button in &buttons {
            let next = button.press(value)?;
            if next <= max_value && seen.insert(next) {
                queue.push_back((next, presses + 1));
            }
        }
    }
    Ok(seen.into_iter().sum())
}

pub fn p1(input_text: &str) -> Result<u64> {
    sum_reachable(input_text, Some(3), u64::MAX)
}

pub fn p2(input_text: &str) -> Result<u64> {
    sum_reachable(input_text, None, 9_999)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn press_and_display_limits() -> Result<()> {
        assert_eq!(p1("[1]")?, 123);
        assert_eq!(p2("[1]")?, 1234);
        assert_eq!(p1("[9] [*9] [/2] [1->9] [oct] [bksp]")?, 4268);
        Ok(())
    }
}
