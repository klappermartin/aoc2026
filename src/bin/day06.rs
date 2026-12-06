use std::collections::HashMap;

type NodeId = usize;
type GridGraph = HashMap<NodeId, Vec<NodeId>>;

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
    // grid with center -> odd-length square -> n x n nodes -> sqrt(n nodes) = length of side
    // step half of side-length in each direction from corner to find center
    for _ in 0..graph.len().isqrt() / 2 {
        // The two forward wires form a square with the next diagonal light.
        let mut forward = graph[&current]
            .iter()
            .copied()
            .filter(|&id| incoming.is_none_or(|(a, b)| id != a && id != b));
        let a = forward.next().expect("expected first forward wire");
        let b = forward.next().expect("expected second forward wire");
        current = graph[&a]
            .iter()
            .copied()
            .find(|&id| id != current && graph[&b].contains(&id))
            .expect("expected a diagonal light");
        incoming = Some((a, b));
    }
    current
}

fn part2(_input: &str) -> usize {
    todo!();
}

fn main() -> std::io::Result<()> {
    aoc2026::run(part1, part2)
}
