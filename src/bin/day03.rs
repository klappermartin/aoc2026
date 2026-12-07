use std::collections::HashSet;

type Point = (isize, isize);

struct Trees {
    positions: Vec<Point>,
    occupied: HashSet<Point>,
}

fn find_trees(input: &str) -> Trees {
    let positions: Vec<(isize, isize)> = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            let y = isize::try_from(y).expect("row index must fit in isize");
            line.char_indices()
                .filter(|&(_, ch)| ch == '#')
                .map(move |(x, _)| {
                    (
                        isize::try_from(x).expect("column index must fit in isize"),
                        y,
                    )
                })
        })
        .collect();

    let occupied: HashSet<_> = positions.iter().copied().collect();

    Trees {
        positions,
        occupied,
    }
}

fn part1(input: &str) -> i64 {
    let mut total: i64 = 0;
    let Trees {
        positions,
        occupied,
    } = find_trees(input);

    // for each tree pair per row, check if it makes a square
    for (i, &(x1, y1)) in positions.iter().enumerate() {
        for &(x2, y2) in positions.iter().skip(i + 1) {
            if y2 != y1 {
                break;
            }

            let corner_match = y1 + (x2 - x1);
            if occupied.contains(&(x1, corner_match)) && occupied.contains(&(x2, corner_match)) {
                total += 1;
            }
        }
    }

    total
}

fn part2(input: &str) -> i64 {
    let mut total: i64 = 0;
    let Trees {
        positions,
        occupied,
    } = find_trees(input);

    for (i, &(x1, y1)) in positions.iter().enumerate() {
        for &(x2, y2) in positions.iter().skip(i + 1) {
            // only consider trees with increasing x and y - never look back to not overcount
            // row order iteration guaranteess (code smell) ascending y
            if x2 <= x1 {
                continue;
            }

            let (dx, dy) = (x2 - x1, y2 - y1);
            let corner_match = (-dy, dx);
            if occupied.contains(&(x1 + corner_match.0, y1 + corner_match.1))
                && occupied.contains(&(x2 + corner_match.0, y2 + corner_match.1))
            {
                total += 1;
            }
        }
    }

    total
}

fn main() -> std::io::Result<()> {
    aoc2026::run(part1, part2)
}
