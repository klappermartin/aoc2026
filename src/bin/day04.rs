fn can_fill_with_repeating(line: &str, k: usize) -> bool {
    // might be able to avoid allocating this? idk how
    let mut repeating_sequence = vec![None; k];

    for (i, ch) in line.char_indices() {
        if ch == '?' {
            continue;
        }

        let slot = repeating_sequence
            .get_mut(i % k)
            .expect("remainder must be within the repeating sequence");
        match *slot {
            None => *slot = Some(ch),
            Some(previous) if previous != ch => return false,
            Some(_) => {}
        }
    }

    true
}

fn shortest_repeting_sequence_length(line: &str) -> usize {
    (1..line.len())
        .find(|&k| can_fill_with_repeating(line, k))
        .unwrap_or(line.len())
}

fn part1(input: &str) -> usize {
    input.lines().map(shortest_repeting_sequence_length).sum()
}

fn part2(input: &str) -> usize {
    let full_sequence: String = input.lines().collect();
    shortest_repeting_sequence_length(&full_sequence)
}

fn main() -> std::io::Result<()> {
    aoc2026::run(part1, part2)
}
