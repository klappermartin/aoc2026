use std::collections::VecDeque;

// A dot is a damaged trace; '#' has no trace.
struct Board {
    width: usize,
    tiles: Vec<char>,
}

impl Board {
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

    fn damaged(&self) -> impl Iterator<Item = usize> {
        self.tiles
            .iter()
            .enumerate()
            .filter_map(|(pos, &tile)| (tile == '.').then_some(pos))
    }

    fn trace_positions(&self) -> impl Iterator<Item = usize> {
        self.tiles
            .iter()
            .enumerate()
            .filter_map(|(pos, &tile)| (tile != '#').then_some(pos))
    }

    fn tile(&self, pos: usize) -> char {
        *self.tiles.get(pos).expect("position on board")
    }

    fn repair_and_queue_neighbors(&mut self, pos: usize, trace: char, queue: &mut VecDeque<usize>) {
        *self.tiles.get_mut(pos).expect("position on board") = trace;
        queue.extend(
            self.neighbors(pos)
                .into_iter()
                .flatten()
                .filter(|&next| self.tile(next) == '.'),
        );
    }

    fn print_time(&self) -> i64 {
        self.tiles
            .iter()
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
                let x = i64::try_from(pos % self.width).expect("column fits in i64");
                let y = i64::try_from(pos / self.width).expect("row fits in i64");
                base * (1 + y + 1000 * x)
            })
            .sum()
    }
}

const fn exits([north, east, south, west]: [Option<usize>; 4], trace: char) -> [Option<usize>; 2] {
    match trace {
        '|' => [north, south],
        '-' => [west, east],
        'F' => [south, east],
        '7' => [south, west],
        'L' => [north, east],
        'J' => [north, west],
        _ => [None, None],
    }
}

#[derive(PartialEq, Eq)]
enum Neighbor {
    Blocked,
    Required(usize),
    Unknown(usize),
}

fn classify_neighbors(board: &Board, pos: usize) -> [Neighbor; 4] {
    board.neighbors(pos).map(|neighbor| {
        let Some(next) = neighbor else {
            return Neighbor::Blocked;
        };
        match board.tile(next) {
            '.' => Neighbor::Unknown(next),
            tile if exits(board.neighbors(next), tile).contains(&Some(pos)) => {
                Neighbor::Required(next)
            }
            _ => Neighbor::Blocked,
        }
    })
}

const fn forced_trace(neighbors: &[Neighbor; 4]) -> Option<char> {
    use Neighbor::{Blocked, Required};

    // Each trace has exactly two exits: two required sides pick them, or two blocked
    // sides leave only the other two. The patterns read [north, east, south, west].
    match neighbors {
        [Required(_), _, Required(_), _] | [_, Blocked, _, Blocked] => Some('|'),
        [_, Required(_), _, Required(_)] | [Blocked, _, Blocked, _] => Some('-'),
        [_, Required(_), Required(_), _] | [Blocked, _, _, Blocked] => Some('F'),
        [_, _, Required(_), Required(_)] | [Blocked, Blocked, _, _] => Some('7'),
        [Required(_), Required(_), _, _] | [_, _, Blocked, Blocked] => Some('L'),
        [Required(_), _, _, Required(_)] | [_, Blocked, Blocked, _] => Some('J'),
        _ => None,
    }
}

fn repair_directly_forced(board: &mut Board, queue: &mut VecDeque<usize>) {
    while let Some(pos) = queue.pop_front() {
        if board.tile(pos) != '.' {
            continue;
        }
        if let Some(trace) = forced_trace(&classify_neighbors(board, pos)) {
            board.repair_and_queue_neighbors(pos, trace, queue);
        }
    }
}

// Follow fixed traces to the next dot (or back to start), counting edges.
fn walk_path(board: &Board, start: usize, first: usize) -> (usize, usize) {
    let (mut prev, mut pos) = (start, first);
    let mut steps = 1;
    while board.tile(pos) != '.' {
        let [a, b] = exits(board.neighbors(pos), board.tile(pos))
            .map(|p| p.expect("trace must stay on the board"));
        let next = if a == prev {
            b
        } else {
            assert_eq!(b, prev, "trace must connect back");
            a
        };
        if pos == start {
            break;
        }
        (prev, pos) = (pos, next);
        steps += 1;
    }
    (pos, steps)
}

fn forced_by_loop(board: &Board, pos: usize, trace_count: usize) -> Option<char> {
    use Neighbor::{Blocked, Required, Unknown};

    // With two unknown sides, the others must differ or local repair would have settled this.
    let mut neighbors = classify_neighbors(board, pos);
    if neighbors.iter().filter(|n| matches!(n, Unknown(_))).count() != 2 {
        return None;
    }

    let incoming = neighbors.iter().find_map(|n| match n {
        Required(next) => Some(*next),
        _ => None,
    })?;

    let (end, steps) = walk_path(board, pos, incoming);
    if steps + 1 == trace_count {
        return None; // This path already covers every trace.
    }

    // If the other end is adjacent, joining it would leave some traces outside the loop.
    let closing_side = neighbors.iter_mut().find(|n| **n == Unknown(end))?;
    *closing_side = Blocked;
    forced_trace(&neighbors)
}

fn repair_loop(board: &mut Board) {
    let trace_count = board.trace_positions().count();
    let mut queue = board.damaged().collect();
    loop {
        repair_directly_forced(board, &mut queue);

        if board.damaged().next().is_none() {
            break;
        }

        let forced: Vec<_> = board
            .damaged()
            .filter_map(|pos| forced_by_loop(board, pos, trace_count).map(|trace| (pos, trace)))
            .collect();

        assert!(
            !forced.is_empty(),
            "loop repair stalled with {} damaged tiles: no forced move found; stronger deductions or backtracking needed",
            board.damaged().count()
        );

        for (pos, trace) in forced {
            board.repair_and_queue_neighbors(pos, trace, &mut queue);
        }
    }

    let start = board.trace_positions().next().expect("expected a trace");
    let [first, _] = exits(board.neighbors(start), board.tile(start));

    let (_, steps) = walk_path(board, start, first.expect("trace must stay on the board"));
    assert_eq!(steps, trace_count, "traces must form a single loop");
}

fn part1(input: &str) -> i64 {
    let mut board = Board::parse(input);
    let mut queue = board.damaged().collect();
    repair_directly_forced(&mut board, &mut queue);
    board.print_time()
}

fn part2(input: &str) -> i64 {
    let mut board = Board::parse(input);
    repair_loop(&mut board);
    board.print_time()
}

fn main() -> std::io::Result<()> {
    aoc2026::run(part1, part2)
}
