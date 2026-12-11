#[derive(Debug, PartialEq, Eq)]
enum Operation {
    Add(i64),
    SubtractFrom(i64),
}

#[derive(Debug, PartialEq, Eq)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

#[derive(Debug, PartialEq, Eq)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

// Both endpoints are included. Undoing i64 operations can cross the i64 bounds.
#[derive(Clone, Copy)]
struct Interval {
    low: i128,
    high: i128,
}

impl Instruction {
    const fn apply(&self, acc: i64) -> i64 {
        let should_run = match self.condition {
            None => true,
            Some(Condition::LessThan(y)) => acc < y,
            Some(Condition::GreaterThan(y)) => acc > y,
        };
        if !should_run {
            return acc;
        }
        match self.operation {
            Operation::Add(x) => acc + x,
            Operation::SubtractFrom(x) => x - acc,
        }
    }

    fn predecessors(&self, target: Interval) -> [Option<Interval>; 2] {
        let mut taken = match self.operation {
            Operation::Add(x) => Interval {
                low: target.low - i128::from(x),
                high: target.high - i128::from(x),
            },
            Operation::SubtractFrom(x) => Interval {
                low: i128::from(x) - target.high,
                high: i128::from(x) - target.low,
            },
        };
        // The guard tests the input to the instruction on both branches.
        let mut skipped = target;
        match self.condition {
            None => return [Some(taken), None],
            Some(Condition::LessThan(y)) => {
                let y = i128::from(y);
                taken.high = taken.high.min(y - 1);
                skipped.low = skipped.low.max(y);
            }
            Some(Condition::GreaterThan(y)) => {
                let y = i128::from(y);
                taken.low = taken.low.max(y + 1);
                skipped.high = skipped.high.min(y);
            }
        }
        [taken, skipped].map(|range| (range.low <= range.high).then_some(range))
    }
}

fn parse_instruction(line: &str) -> Option<Instruction> {
    let parts: Vec<_> = line.split_whitespace().collect();
    let (operation, suffix) = match parts.as_slice() {
        ["acc", "=", "acc", "+", x, rest @ ..] => (Operation::Add(x.parse().ok()?), rest),
        ["acc", "=", x, "-", "acc", rest @ ..] => (Operation::SubtractFrom(x.parse().ok()?), rest),
        _ => return None,
    };
    let condition = match suffix {
        [] => None,
        ["if", "acc", "<", y] => Some(Condition::LessThan(y.parse().ok()?)),
        ["if", "acc", ">", y] => Some(Condition::GreaterThan(y.parse().ok()?)),
        _ => return None,
    };
    Some(Instruction {
        operation,
        condition,
    })
}

fn parse_program(input: &str) -> Option<Vec<Instruction>> {
    input.lines().map(parse_instruction).collect()
}

fn run_program(program: &[Instruction], initial: i64) -> i64 {
    program.iter().fold(initial, |acc, step| step.apply(acc))
}

fn possible_inputs(program: &[Instruction], output: i128) -> Vec<Interval> {
    let target = Interval {
        low: output,
        high: output,
    };
    program.iter().rfold(vec![target], |ranges, step| {
        let predecessors = ranges
            .into_iter()
            .flat_map(|range| step.predecessors(range))
            .flatten()
            .collect();
        merge_intervals(predecessors)
    })
}

fn merge_intervals(mut ranges: Vec<Interval>) -> Vec<Interval> {
    ranges.sort_unstable_by_key(|range| range.low);
    let mut merged: Vec<Interval> = Vec::new();
    for range in ranges {
        if let Some(last) = merged.last_mut()
            && range.low <= last.high + 1
        {
            last.high = last.high.max(range.high);
        } else {
            merged.push(range);
        }
    }
    merged
}

fn part1(input: &str) -> i64 {
    let program = parse_program(input).expect("valid warehouse program");
    run_program(&program, 2026)
}

fn part2(input: &str) -> i128 {
    let program = parse_program(input).expect("valid warehouse program");
    possible_inputs(&program, 2026)
        .iter()
        .map(|range| range.high - range.low + 1)
        .sum()
}

fn main() -> std::io::Result<()> {
    aoc2026::run(part1, part2)
}
