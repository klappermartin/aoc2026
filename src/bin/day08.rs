struct PassPasswordPass {
    seed: Vec<char>,
    start: usize,
    len: usize,
}

fn parse_input(input: &str) -> PassPasswordPass {
    let mut values = input.lines().map(|line| {
        let (_, value) = line.split_once(':').expect("expected a label and ':'");
        value.trim()
    });
    let seed = values.next().expect("missing seed").chars().collect();
    let start = values
        .next()
        .expect("missing password start")
        .parse()
        .expect("password start must be a nonnegative integer");
    let len = values
        .next()
        .expect("missing password length")
        .parse()
        .expect("password length must be a nonnegative integer");

    PassPasswordPass { seed, start, len }
}

fn append_step(current_seq: &mut Vec<char>, n: usize) {
    let start = n - 1;
    for i in (start..start + n).rev() {
        let letter = *current_seq.get(i).expect("step extends past the sequence");
        current_seq.push(letter);
    }
}

fn part1(input: &str) -> String {
    let PassPasswordPass { seed, start, len } = parse_input(input);

    let mut sequence = seed;
    let offset = start
        .checked_sub(1)
        .expect("password start must be at least 1");
    let end = offset + len;
    for step in 1.. {
        if sequence.len() >= end {
            break;
        }
        append_step(&mut sequence, step);
    }

    sequence.into_iter().skip(offset).take(len).collect()
}

fn part2(_input: &str) -> usize {
    todo!()
}

fn main() -> std::io::Result<()> {
    aoc2026::run(part1, part2)
}
