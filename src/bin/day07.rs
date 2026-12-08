use std::collections::HashMap;
use std::fmt;

#[derive(Debug, PartialEq)]
struct Position(i128, i128);

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

fn parse_position(coordinates: &str) -> Position {
    let (x, y) = coordinates.split_once(',').expect("coordinate pair");
    Position(
        x.parse().expect("x coordinate"),
        y.parse().expect("y coordinate"),
    )
}

const fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs()
}

// The weighted sum of the node positions equals the known total.
struct PositionEquation<'a> {
    coefficients: HashMap<&'a str, i128>,
    known_total: Position,
}

impl<'a> PositionEquation<'a> {
    fn new(terms: &[(&'a str, i128)], known_total: Position) -> Self {
        let mut equation = Self {
            coefficients: HashMap::new(),
            known_total,
        };
        for &(node, weight) in terms {
            equation.add_term(node, weight);
        }
        equation
    }

    fn add_term(&mut self, name: &'a str, weight: i128) {
        let total = self.coefficients.entry(name).or_default();
        *total += weight;
        if *total == 0 {
            self.coefficients.remove(name);
        }
    }

    fn eliminate(&mut self, node: &str, using: &Self) {
        let Some(&weight) = self.coefficients.get(node) else {
            return;
        };
        let &pivot = using.coefficients.get(node).expect("pivot in equation");
        let divisor = gcd(pivot, weight);
        let (scale, multiple) = (pivot / divisor, weight / divisor);
        for amount in self.coefficients.values_mut() {
            *amount *= scale;
        }
        for (&other, &amount) in &using.coefficients {
            self.add_term(other, -multiple * amount);
        }
        self.known_total.0 = self.known_total.0 * scale - multiple * using.known_total.0;
        self.known_total.1 = self.known_total.1 * scale - multiple * using.known_total.1;
    }
}

fn parse_equation(line: &str) -> Option<PositionEquation<'_>> {
    let parts: Vec<_> = line.split_whitespace().collect();
    match *parts.as_slice() {
        [node, "is", "at", xy] => Some(PositionEquation::new(&[(node, 1)], parse_position(xy))),
        [node, "is", offset, "from", start] => Some(PositionEquation::new(
            &[(node, 1), (start, -1)],
            parse_position(offset),
        )),
        [node, "is", "between", a, "and", b] => Some(PositionEquation::new(
            &[(node, 2), (a, -1), (b, -1)],
            Position(0, 0),
        )),
        _ => None,
    }
}

#[derive(Default)]
struct EquationSystem<'a> {
    // Each pivot node occurs only in its own row.
    rows: HashMap<&'a str, PositionEquation<'a>>,
}

impl<'a> EquationSystem<'a> {
    fn insert(&mut self, mut equation: PositionEquation<'a>) {
        for (&pivot, row) in &self.rows {
            equation.eliminate(pivot, row);
        }
        let Some((&pivot, _)) = equation
            .coefficients
            .iter()
            .min_by_key(|&(node, weight)| (weight.unsigned_abs(), node))
        else {
            assert_eq!(
                equation.known_total,
                Position(0, 0),
                "inconsistent positions"
            );
            return;
        };
        for row in self.rows.values_mut() {
            row.eliminate(pivot, &equation);
        }
        self.rows.insert(pivot, equation);
    }

    fn position(&self, node: &str) -> Option<Position> {
        let row = self.rows.get(node)?;
        if row.coefficients.len() != 1 {
            return None;
        }
        let weight = row.coefficients.get(node)?;
        let Position(x, y) = row.known_total;
        assert!(x % weight == 0 && y % weight == 0, "integer position");
        Some(Position(x / weight, y / weight))
    }
}

fn resolve_position(input: &str, target: &str) -> Option<Position> {
    let mut system = EquationSystem::default();
    input.lines().find_map(|line| {
        system.insert(parse_equation(line).expect("valid instruction"));
        system.position(target)
    })
}

fn part1(input: &str) -> Position {
    resolve_position(input, "SHOVEL").expect("SHOVEL position can be resolved")
}

fn part2(input: &str) -> Position {
    resolve_position(input, "X").expect("X position can be resolved")
}

fn main() -> std::io::Result<()> {
    aoc2026::run(part1, part2)
}
