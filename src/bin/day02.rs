const SEQUENCE: &str = "roygbv";

fn part1(input: &str) -> usize {
    let positions = input
        .trim()
        .chars()
        .map(|ch| SEQUENCE.find(ch).expect("expected a color from roygbv"));

    let mut current = 0; // start on red
    let mut total = 0;
    for next in positions {
        if next > current {
            total += next - current;
        } else {
            total += SEQUENCE.len() - current + next;
        }
        current = next;
    }

    total
}

fn part2(input: &str) -> usize {
    // from r to r is SEQUENCE.length (full distance)
    // then going to second furthest away (v) is 5, then until v is exhausted 6 again
    // loss of 1 per presence of character
    // -> length of input sequence * lenght of characters - maximum loss (5 here if `o` is present etc)
    const LEFT_FROM_RED: &str = "rvbgyo";
    let input_sequence = input.trim();
    let furthest_left = input_sequence
        .chars()
        .map(|ch| LEFT_FROM_RED.find(ch).expect("invalid color"))
        .max()
        .unwrap_or(0);

    input_sequence.len() * SEQUENCE.len() - furthest_left
}

fn main() -> std::io::Result<()> {
    aoc2026::run(part1, part2)
}
