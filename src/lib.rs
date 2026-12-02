use std::{env, fmt::Display, io};

/// Read the puzzle input from stdin and print either the requested answer or both parts.
///
/// # Errors
/// Returns an error if stdin cannot be read or the optional part argument is invalid.
pub fn run<A: Display, B: Display>(
    part1: impl FnOnce(&str) -> A,
    part2: impl FnOnce(&str) -> B,
) -> io::Result<()> {
    let input = io::read_to_string(io::stdin().lock())?;
    let mut args = env::args().skip(1);
    match (args.next().as_deref(), args.next()) {
        (Some("1"), None) => println!("{}", part1(&input)),
        (Some("2"), None) => println!("{}", part2(&input)),
        (None, None) => {
            println!("Part 1: {}", part1(&input));
            println!("Part 2: {}", part2(&input));
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected part 1 or 2",
            ));
        }
    }
    Ok(())
}
