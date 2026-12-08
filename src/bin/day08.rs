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

// ? recursive better?
fn letter_at_pos(seed: &[char], mut pos: usize) -> char {
    // sequence length = L = N * (N+1) / 2 + seed.len()
    // find largest N where L <= pos - seed.len() -> next N introduces adds pos
    // N * (N+1) /2 <= pos - seed.len() -> N = (sqrt(8 * (pos - seed.len()) + 1) - 1) / 2
    while pos >= seed.len() {
        let offset = u128::try_from(pos - seed.len()).expect("offset fits in u128");
        let n = ((8 * offset + 1).isqrt() - 1) / 2;

        // relative position of pos in the current N block
        let index_in_block = offset - n * (n + 1) / 2;
        // undo the reverse ordering
        pos = usize::try_from(2 * n - index_in_block).expect("source index fits in usize");
    }
    *seed.get(pos).expect("position traced back into the seed")
}

fn part2(input: &str) -> String {
    let PassPasswordPass { seed, start, len } = parse_input(input);

    let offset = start
        .checked_sub(1)
        .expect("password start must be at least 1")
        .checked_add(100_000_000_000_000)
        .expect("part 2 offset should fit");
    let end = offset + len;

    // trace back each character, even though they are likely all in the same characters
    // added by the same N increase
    // ? on the trace back they might cross ranges ? not verified
    (offset..end).map(|pos| letter_at_pos(&seed, pos)).collect()
}

fn main() -> std::io::Result<()> {
    aoc2026::run(part1, part2)
}
