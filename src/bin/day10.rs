use std::collections::{HashSet, VecDeque};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Position {
    x: usize,
    y: usize,
}

impl Position {
    fn neighbors(self) -> impl Iterator<Item = Self> {
        [(0, -1), (1, 0), (0, 1), (-1, 0)]
            .into_iter()
            .filter_map(move |(dx, dy)| {
                Some(Self {
                    x: self.x.checked_add_signed(dx)?,
                    y: self.y.checked_add_signed(dy)?,
                })
            })
    }
}

struct Labyrinth {
    width: usize,
    height: usize,
    crystals: HashSet<Position>,
    robot_starts: Vec<Position>,
    shelters: Vec<Position>,
}

impl Labyrinth {
    fn parse(rows: &[&str]) -> Self {
        let width = rows.first().expect("expected a labyrinth row").len();
        let mut crystals = HashSet::new();
        let mut robot_starts = Vec::new();
        let mut shelters = Vec::new();
        for (y, row) in rows.iter().enumerate() {
            assert_eq!(row.len(), width, "expected a rectangular labyrinth");
            for (x, tile) in row.bytes().enumerate() {
                let pos = Position { x, y };
                match tile {
                    b'#' => {
                        crystals.insert(pos);
                    }
                    b'@' => robot_starts.push(pos),
                    b'S' => shelters.push(pos),
                    other => assert_eq!(other, b'.', "unknown labyrinth tile"),
                }
            }
        }
        Self {
            width,
            height: rows.len(),
            crystals,
            robot_starts,
            shelters,
        }
    }

    fn is_walkable(&self, pos: Position) -> bool {
        pos.x < self.width && pos.y < self.height && !self.crystals.contains(&pos)
    }

    fn distance_to_only_robot(&self, shelter: Position) -> usize {
        let mut seen = HashSet::from([shelter]);
        let mut queue = VecDeque::from([(shelter, 0)]);
        let mut robot_distance = None;
        while let Some((pos, distance)) = queue.pop_front() {
            if self.robot_starts.contains(&pos) {
                assert!(
                    robot_distance.is_none(),
                    "multiple robots reachable from shelter at ({}, {})",
                    shelter.x,
                    shelter.y
                );
                robot_distance = Some(distance);
            }
            for next in pos.neighbors() {
                if self.is_walkable(next) && seen.insert(next) {
                    queue.push_back((next, distance + 1));
                }
            }
        }
        robot_distance.expect("no robot reachable from shelter")
    }

    fn minimum_instructions(&self) -> usize {
        self.shelters
            .iter()
            .map(|&shelter| self.distance_to_only_robot(shelter))
            .sum()
    }
}

fn parse_input(input: &str) -> Vec<Labyrinth> {
    let rows: Vec<_> = input.lines().collect();
    rows.split(|row| row.is_empty())
        .filter(|region| !region.is_empty())
        .map(Labyrinth::parse)
        .collect()
}

fn part1(input: &str) -> usize {
    parse_input(input)
        .iter()
        .map(Labyrinth::minimum_instructions)
        .product()
}

fn part2(_input: &str) -> usize {
    todo!()
}

fn main() -> std::io::Result<()> {
    aoc2026::run(part1, part2)
}
