use std::collections::VecDeque;

struct Grid {
    width: usize,
    tiles: Vec<char>,
}

impl Grid {
    fn parse(input: &str) -> Self {
        let width = input.lines().next().map_or(0, |line| line.chars().count());
        let mut tiles = Vec::new();
        for line in input.lines() {
            let start = tiles.len();
            tiles.extend(line.chars());
            assert_eq!(tiles.len() - start, width, "expected a rectangular board");
        }
        Self { width, tiles }
    }

    // Clockwise from north.
    fn neighbors(&self, pos: usize) -> [Option<usize>; 4] {
        let x = pos % self.width;
        [
            pos.checked_sub(self.width),
            (x + 1 < self.width).then_some(pos + 1),
            (pos + self.width < self.tiles.len()).then_some(pos + self.width),
            (x > 0).then(|| pos - 1),
        ]
    }
}

enum Neighbor {
    Blocked,
    Required,
    Unknown,
}

fn classify(tile: Option<char>, connects_back: &str) -> Neighbor {
    match tile {
        Some('.') => Neighbor::Unknown,
        Some(ch) if connects_back.contains(ch) => Neighbor::Required,
        _ => Neighbor::Blocked,
    }
}

fn forced_trace([north, east, south, west]: [Option<char>; 4]) -> Option<char> {
    use Neighbor::{Blocked, Required};

    match [
        classify(north, "|F7"),
        classify(east, "-7J"),
        classify(south, "|LJ"),
        classify(west, "-FL"),
    ] {
        [Required, _, Required, _] | [_, Blocked, _, Blocked] => Some('|'),
        [_, Required, _, Required] | [Blocked, _, Blocked, _] => Some('-'),
        [_, Required, Required, _] | [Blocked, _, _, Blocked] => Some('F'),
        [_, _, Required, Required] | [Blocked, Blocked, _, _] => Some('7'),
        [Required, Required, _, _] | [_, _, Blocked, Blocked] => Some('L'),
        [Required, _, _, Required] | [_, Blocked, Blocked, _] => Some('J'),
        _ => None,
    }
}

fn part1(input: &str) -> i64 {
    let mut grid = Grid::parse(input);
    let mut queue: VecDeque<_> = grid
        .tiles
        .iter()
        .enumerate()
        .filter_map(|(pos, &tile)| (tile == '.').then_some(pos))
        .collect();

    while let Some(pos) = queue.pop_front() {
        if grid.tiles.get(pos) != Some(&'.') {
            continue;
        }

        let neighbors = grid.neighbors(pos);
        let tiles = neighbors.map(|p| p.and_then(|p| grid.tiles.get(p).copied()));
        if let Some(trace) = forced_trace(tiles) {
            *grid.tiles.get_mut(pos).expect("queued tile exists") = trace;
            queue.extend(
                neighbors
                    .into_iter()
                    .flatten()
                    .filter(|&p| grid.tiles.get(p) == Some(&'.')),
            );
        }
    }

    grid.tiles
        .into_iter()
        .enumerate()
        .map(|(pos, tile)| {
            let base = match tile {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            let x = i64::try_from(pos % grid.width).expect("column fits in i64");
            let y = i64::try_from(pos / grid.width).expect("row fits in i64");
            base * (1 + y + 1000 * x)
        })
        .sum()
}

fn part2(_input: &str) -> usize {
    todo!()
}

fn main() -> std::io::Result<()> {
    aoc2026::run(part1, part2)
}
