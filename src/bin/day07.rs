use std::collections::HashMap;
use std::fmt;

type NodeId = String;

#[derive(Clone, Copy)]
struct Position(i32, i32);

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

fn parse_position(coordinates: &str) -> Position {
    let (x, y) = coordinates.split_once(',').expect("coordinate pair");
    Position(
        x.parse().expect("valid x coordinate"),
        y.parse().expect("valid y coordinate"),
    )
}

enum Instruction {
    Relative {
        start_node: NodeId,
        delta_x: i32,
        delta_y: i32,
    },
    Between {
        start_node: NodeId,
        end_node: NodeId,
    },
}

struct ParsedInstructions {
    node_positions: HashMap<NodeId, Position>,
    instructions: HashMap<NodeId, Instruction>,
}

fn parse_instructions(input: &str) -> ParsedInstructions {
    let mut node_positions = HashMap::new();
    let mut instructions = HashMap::new();

    for line in input.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        match parts.as_slice() {
            [target, "is", "between", start, "and", end] => {
                instructions.insert(
                    (*target).to_string(),
                    Instruction::Between {
                        start_node: (*start).to_string(),
                        end_node: (*end).to_string(),
                    },
                );
                Some(())
            }
            [target, "is", "at", coordinates] => {
                node_positions.insert((*target).to_string(), parse_position(coordinates));
                Some(())
            }
            [target, "is", offset, "from", start] => {
                let Position(delta_x, delta_y) = parse_position(offset);
                instructions.insert(
                    (*target).to_string(),
                    Instruction::Relative {
                        start_node: (*start).to_string(),
                        delta_x,
                        delta_y,
                    },
                );
                Some(())
            }
            _ => None,
        }
        .expect("valid instruction");
    }

    ParsedInstructions {
        node_positions,
        instructions,
    }
}

fn resolve_position(
    node: &str,
    instructions: &HashMap<NodeId, Instruction>,
    node_positions: &mut HashMap<NodeId, Position>,
) -> Position {
    if let Some(position) = node_positions.get(node) {
        return *position;
    }

    let position = match instructions
        .get(node)
        .expect("expect node with unknown position to have instruction")
    {
        Instruction::Relative {
            start_node,
            delta_x,
            delta_y,
        } => {
            let real_start_position = resolve_position(start_node, instructions, node_positions);
            Position(
                real_start_position.0 + *delta_x,
                real_start_position.1 + *delta_y,
            )
        }
        Instruction::Between {
            start_node,
            end_node,
        } => {
            let start_node = resolve_position(start_node, instructions, node_positions);
            let end_node = resolve_position(end_node, instructions, node_positions);
            Position(
                i32::midpoint(start_node.0, end_node.0),
                i32::midpoint(start_node.1, end_node.1),
            )
        }
    };
    node_positions.insert(node.to_string(), position);
    position
}

fn part1(input: &str) -> Position {
    let ParsedInstructions {
        mut node_positions,
        instructions,
    } = parse_instructions(input);

    resolve_position("SHOVEL", &instructions, &mut node_positions)
}

fn part2(input: &str) -> Position {
    let ParsedInstructions {
        mut node_positions,
        instructions,
    } = parse_instructions(input);

    resolve_position("X", &instructions, &mut node_positions)
}

fn main() -> std::io::Result<()> {
    aoc2026::run(part1, part2)
}
