use std::collections::HashSet;

enum ButtonOperation {
    Number(usize),
    Divide(usize),
    Multiply(usize),
    Substitute { from: usize, to: usize },
    Oct,
    Bksp,
}

impl ButtonOperation {
    fn parse(raw: &str) -> Self {
        let label = raw
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
            .expect("expected button in shape [X]");

        let parse_to_numer = |s: &str| s.parse::<usize>().expect("expected a button operand");
        match label {
            "oct" => Self::Oct,
            "bksp" => Self::Bksp,
            _ => {
                if let Some(n) = label.strip_prefix('/') {
                    return Self::Divide(parse_to_numer(n));
                }
                if let Some(n) = label.strip_prefix('*') {
                    return Self::Multiply(parse_to_numer(n));
                }
                label.split_once("->").map_or_else(
                    || Self::Number(parse_to_numer(label)),
                    |(from, to)| Self::Substitute {
                        from: parse_to_numer(from),
                        to: parse_to_numer(to),
                    },
                )
            }
        }
    }

    fn apply(&self, value: usize) -> usize {
        match self {
            Self::Number(number) => format!("{value}{number}")
                .parse()
                .expect("appended value must fit in usize"),
            Self::Divide(by) => value / by,
            Self::Multiply(by) => value * by,
            Self::Substitute { from, to } => value
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .expect("substituted value must fit in usize"),
            Self::Oct => format!("{value:o}")
                .parse()
                .expect("octal display digits must fit in usize"),
            Self::Bksp => value / 10,
        }
    }
}

fn collect_values(
    buttons: &[ButtonOperation],
    value: usize,
    presses: usize,
    values: &mut HashSet<usize>,
) {
    values.insert(value);
    if presses == 3 {
        return;
    }

    for button in buttons {
        let next = button.apply(value);
        if presses == 0 && next == value {
            continue;
        }
        collect_values(buttons, next, presses + 1, values);
    }
}

// ? can surely be done without deep recursion
fn brute_force_recurse(buttons: &[ButtonOperation], value: usize, values: &mut HashSet<usize>) {
    values.insert(value);

    for button in buttons {
        let next = button.apply(value);

        if values.contains(&next) || next > 9999 {
            continue;
        }

        brute_force_recurse(buttons, next, values);
    }
}

fn part1(input: &str) -> usize {
    let buttons: Vec<_> = input
        .split_whitespace()
        .map(ButtonOperation::parse)
        .collect();
    let mut values = HashSet::new();
    collect_values(&buttons, 0, 0, &mut values);
    values.into_iter().sum()
}

fn part2(input: &str) -> usize {
    let buttons: Vec<_> = input
        .split_whitespace()
        .map(ButtonOperation::parse)
        .collect();
    let mut values = HashSet::new();
    brute_force_recurse(&buttons, 0, &mut values);
    values.into_iter().sum()
}

fn main() -> std::io::Result<()> {
    aoc2026::run(part1, part2)
}
