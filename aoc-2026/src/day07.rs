use anyhow::{bail, ensure, Context, Result};
use z3::{
    ast::{Bool, Real},
    SatResult, Solver,
};

fn coordinates(text: &str) -> Result<[Real; 2]> {
    let (x, y) = text.split_once(',').context("Missing coordinate")?;
    Ok([
        Real::from_rational(x.parse()?, 1),
        Real::from_rational(y.parse()?, 1),
    ])
}

fn point(name: &str) -> [Real; 2] {
    [
        Real::new_const(format!("{name}.x")),
        Real::new_const(format!("{name}.y")),
    ]
}

fn locate(input_text: &str, target: &str) -> Result<String> {
    let solver = Solver::new();
    let two = Real::from_rational(2, 1);
    for line in input_text.lines() {
        let words: Vec<_> = line.split_whitespace().collect();
        let (left, right) = match words.as_slice() {
            [name, "is", "at", location] => (point(name), coordinates(location)?),
            [name, "is", offset, "from", other] => {
                let [x, y] = point(other);
                let [dx, dy] = coordinates(offset)?;
                (point(name), [x + dx, y + dy])
            }
            [name, "is", "between", a, "and", b] => {
                let [x, y] = point(name);
                let [ax, ay] = point(a);
                let [bx, by] = point(b);
                ([x * &two, y * &two], [ax + bx, ay + by])
            }
            _ => bail!("Invalid location rule: {line}"),
        };
        for (left, right) in left.iter().zip(right) {
            solver.assert(left.eq(right));
        }
    }
    ensure!(
        solver.check() == SatResult::Sat,
        "Location rules have no solution"
    );
    let model = solver.get_model().context("Missing location model")?;
    let [x, y] = point(target);
    let x_value = model.eval(&x, true).context("Missing x coordinate")?;
    let y_value = model.eval(&y, true).context("Missing y coordinate")?;
    solver.assert(Bool::or(&[x.ne(&x_value), y.ne(&y_value)]));
    ensure!(
        solver.check() == SatResult::Unsat,
        "Location of {target} is not unique"
    );

    let (x, x_den) = x_value.as_rational().context("Invalid x coordinate")?;
    let (y, y_den) = y_value.as_rational().context("Invalid y coordinate")?;
    ensure!(
        x_den == 1 && y_den == 1,
        "Expected integer coordinates for {target}"
    );
    Ok(format!("{x},{y}"))
}

pub fn p1(input_text: &str) -> Result<String> {
    locate(input_text, "SHOVEL")
}

pub fn p2(input_text: &str) -> Result<String> {
    locate(input_text, "X")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_midpoints_in_both_directions() -> Result<()> {
        let input = "A is at 1,1\nB is between A and C\nC is at 4,3\nSHOVEL is between A and D\nD is +3,+2 from C\nSHOVEL is between C and X";
        assert_eq!(p1(input)?, "4,3");
        assert_eq!(p2(input)?, "4,3");
        Ok(())
    }
}
