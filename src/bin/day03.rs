fn part1(input: &str) -> i64 {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let mut total = 0;

    for (y, row) in grid.iter().enumerate() {
        let trees: Vec<usize> = row
            .iter()
            .enumerate()
            .filter_map(|(x, &cell)| (cell == b'#').then_some(x))
            .collect();

        // for each tree pair per row, check if it makes a square
        for (i, &left) in trees.iter().enumerate() {
            for &right in &trees[i + 1..] {
                let side = right - left;
                let Some(bottom) = grid.get(y + side) else {
                    break;
                };
                if bottom[left] == b'#' && bottom[right] == b'#' {
                    total += 1;
                }
            }
        }
    }

    total
}

fn part2(_input: &str) -> i64 {
    todo!()
}

fn main() -> std::io::Result<()> {
    aoc2026::run(part1, part2)
}
