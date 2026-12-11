use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque, hash_map::Entry};

const DIRECTIONS: [(isize, isize); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Position {
    x: usize,
    y: usize,
}

impl Position {
    fn step(self, (dx, dy): (isize, isize)) -> Option<Self> {
        Some(Self {
            x: self.x.checked_add_signed(dx)?,
            y: self.y.checked_add_signed(dy)?,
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

    fn shelter_distances(&self) -> HashMap<Position, usize> {
        let mut distances = HashMap::new();
        for &shelter in &self.shelters {
            assert!(
                distances.insert(shelter, 0).is_none(),
                "two shelters share a component"
            );
            let mut queue = VecDeque::from([(shelter, 0)]);
            let mut found_robot = false;
            while let Some((pos, distance)) = queue.pop_front() {
                if self.robot_starts.contains(&pos) {
                    assert!(
                        !found_robot,
                        "multiple robots reachable from shelter at ({}, {})",
                        shelter.x, shelter.y
                    );
                    found_robot = true;
                }
                for next in DIRECTIONS.into_iter().filter_map(|dir| pos.step(dir)) {
                    if self.is_walkable(next)
                        && let Entry::Vacant(entry) = distances.entry(next)
                    {
                        entry.insert(distance + 1);
                        queue.push_back((next, distance + 1));
                    }
                }
            }
            assert!(found_robot, "no robot reachable from shelter");
        }
        assert_eq!(
            self.shelters.len(),
            self.robot_starts.len(),
            "expected one shelter per robot"
        );
        distances
    }

    fn broadcast(&self, positions: &[Position], direction: (isize, isize)) -> Vec<Position> {
        positions
            .iter()
            .map(|&pos| {
                pos.step(direction)
                    .filter(|&next| self.is_walkable(next))
                    .unwrap_or(pos)
            })
            .collect()
    }

    fn minimum_instructions(&self) -> usize {
        let distances = self.shelter_distances();
        self.robot_starts
            .iter()
            .map(|pos| distances.get(pos).expect("reachable shelter"))
            .sum()
    }

    fn minimum_broadcasts(&self) -> Option<usize> {
        let distances = self.shelter_distances();
        // A*: the furthest robot needs at least this many more broadcasts.
        // One broadcast reduces that bound by at most one, so the first pop is optimal for each state.
        let mut seen = HashSet::new();
        // Pop the lowest estimated total first; on ties, prefer more broadcasts already used.
        let mut queue = BinaryHeap::from([(
            Reverse(furthest(&self.robot_starts, &distances)),
            0,
            self.robot_starts.clone(),
        )]);
        while let Some((_, used, positions)) = queue.pop() {
            if positions.iter().all(|pos| self.shelters.contains(pos)) {
                return Some(used);
            }
            if !seen.insert(positions.clone()) {
                continue;
            }
            for dir in DIRECTIONS {
                let next = self.broadcast(&positions, dir);
                if next == positions {
                    continue;
                }
                let next_used = used + 1;
                let estimated_total = next_used + furthest(&next, &distances);
                queue.push((Reverse(estimated_total), next_used, next));
            }
        }
        None
    }
}

fn furthest(positions: &[Position], distances: &HashMap<Position, usize>) -> usize {
    positions
        .iter()
        .map(|pos| *distances.get(pos).expect("reachable shelter"))
        .max()
        .unwrap_or(0)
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

fn part2(input: &str) -> usize {
    parse_input(input)
        .iter()
        .map(|labyrinth| {
            labyrinth
                .minimum_broadcasts()
                .expect("no broadcast sequence reaches all shelters")
        })
        .product()
}

fn main() -> std::io::Result<()> {
    aoc2026::run(part1, part2)
}
