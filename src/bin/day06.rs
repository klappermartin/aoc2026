use std::collections::{HashMap, VecDeque};
use std::fmt;

type NodeId = usize;
type GridGraph = HashMap<NodeId, Vec<NodeId>>;

fn neighbors_of(graph: &GridGraph, node: NodeId) -> &[NodeId] {
    graph.get(&node).expect("expected node in graph")
}

fn parse_line(line: &str) -> (NodeId, Vec<NodeId>) {
    let (source_text, neighbors_text) = line.split_once('-').expect("expected source-neighbors");
    let source = source_text.parse::<NodeId>().expect("invalid source ID");
    let neighbors = neighbors_text
        .split(',')
        .map(|id| id.parse::<NodeId>().expect("invalid neighbor ID"))
        .collect();

    (source, neighbors)
}

fn parse_graph(input: &str) -> GridGraph {
    let mut graph = GridGraph::new();
    for (source, neighbors) in input.lines().map(parse_line) {
        for target in neighbors {
            graph.entry(source).or_default().push(target);
            graph.entry(target).or_default().push(source);
        }
    }
    graph
}

fn part1(input: &str) -> usize {
    let graph = parse_graph(input);

    let mut incoming = None;

    // start at corner
    let mut current = graph
        .iter()
        .find_map(|(&id, neighbors)| (neighbors.len() == 2).then_some(id))
        .expect("expected a corner");
    // n nodes per side -> n - 1 wire hops along each edge
    // take (n - 1) / 2 diagonal steps from the corner to reach the center
    for _ in 0..graph.len().isqrt() / 2 {
        // The two forward wires form a square with the next diagonal light.
        let mut forward = neighbors_of(&graph, current)
            .iter()
            .copied()
            .filter(|&id| incoming.is_none_or(|(a, b)| id != a && id != b));
        let a = forward.next().expect("expected first forward wire");
        let b = forward.next().expect("expected second forward wire");
        current = neighbors_of(&graph, a)
            .iter()
            .copied()
            .find(|&id| id != current && neighbors_of(&graph, b).contains(&id))
            .expect("expected a diagonal light");
        incoming = Some((a, b));
    }
    current
}

#[derive(Clone, Copy)]
struct Position(i32, i32);

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

struct VisitNode {
    previous: NodeId,
    current: NodeId,
}

fn part2(input: &str) -> Position {
    const ANCHORS: [(NodeId, Position); 3] = [
        (1, Position(47, 30)),
        (2, Position(29, 59)),
        (3, Position(56, 35)),
    ];
    let [
        (origin, Position(x1, y1)),
        (second, Position(x2, y2)),
        (third, Position(x3, y3)),
    ] = ANCHORS;

    let graph = parse_graph(input);

    // origin gets 0,0 - call the first neighbor east and the first perpendicular one north
    // record each neighbor's relative position and queue it
    let mut node_positions = HashMap::from([(origin, Position(0, 0))]);
    let origin_neighbors = neighbors_of(&graph, origin);
    let east = *origin_neighbors
        .first()
        .expect("expected an origin neighbor");
    let mut vertical = 1;
    let mut queue: VecDeque<VisitNode> = origin_neighbors
        .iter()
        .map(|&target| {
            let pos = if target == east {
                Position(1, 0)
            } else if neighbors_of(&graph, east)
                .iter()
                .any(|&s| s != origin && neighbors_of(&graph, target).contains(&s))
            {
                // perpendicular neighbors share a square with the east edge.
                let pos = Position(0, vertical);
                vertical = -vertical;
                pos
            } else {
                Position(-1, 0)
            };
            node_positions.insert(target, pos);
            VisitNode {
                previous: origin,
                current: target,
            }
        })
        .collect();

    // walk the grid until all fixed + the target node have been seen
    while !node_positions.contains_key(&second)
        || !node_positions.contains_key(&third)
        || !node_positions.contains_key(&2026)
    {
        let next = queue
            .pop_front()
            .expect("expected a path to the target and anchors");

        let previous = next.previous;
        let current = next.current;
        let &Position(ax, ay) = node_positions
            .get(&previous)
            .expect("expected previous position");
        let &Position(bx, by) = node_positions
            .get(&current)
            .expect("expected current position");

        let neighbors = neighbors_of(&graph, current);
        let neighbors_of_prev = neighbors_of(&graph, previous);

        for &neighbor in neighbors {
            if node_positions.contains_key(&neighbor) {
                continue;
            }

            let fourth_corner = neighbors_of_prev.iter().copied().find(|&prev_neighbor| {
                prev_neighbor != current && neighbors_of(&graph, neighbor).contains(&prev_neighbor)
            });

            // turn -> copy the step along the opposite edge of the square
            // straight -> repeat the step from previous to current
            let (dx, dy) = fourth_corner.map_or_else(
                || (bx - ax, by - ay),
                |corner| {
                    let &Position(cx, cy) = node_positions
                        .get(&corner)
                        .expect("expected corner position");
                    (cx - ax, cy - ay)
                },
            );

            // record the neighbor's position and queue it
            node_positions.insert(neighbor, Position(bx + dx, by + dy));
            queue.push_back(VisitNode {
                previous: current,
                current: neighbor,
            });
        }
    }

    let &Position(u2, v2) = node_positions
        .get(&second)
        .expect("expected second anchor position");
    let &Position(u3, v3) = node_positions
        .get(&third)
        .expect("expected third anchor position");
    let &Position(u, v) = node_positions.get(&2026).expect("expected target position");

    // express the target offset as a mix of the trips 1 -> 2 and 1 -> 3
    // both weights have det as their denominator; divide only at the end
    let det = u2 * v3 - u3 * v2;
    let weight2_num = u * v3 - u3 * v;
    let weight3_num = u2 * v - u * v2;

    // take the same mix of real offsets, starting at anchor 1
    Position(
        x1 + (weight2_num * (x2 - x1) + weight3_num * (x3 - x1)) / det,
        y1 + (weight2_num * (y2 - y1) + weight3_num * (y3 - y1)) / det,
    )
}

fn main() -> std::io::Result<()> {
    aoc2026::run(part1, part2)
}
