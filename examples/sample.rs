use std::{env, error::Error, io, num::NonZeroUsize};

fn main() -> Result<(), Box<dyn Error>> {
    let number: NonZeroUsize = env::args().nth(1).as_deref().unwrap_or("1").parse()?;
    let markdown = io::read_to_string(io::stdin().lock())?;
    let lines: Vec<_> = markdown.lines().collect();

    // aoc-cli uses bare ``` lines: prose, sample, prose, sample, ...
    let block = lines
        .split(|line| *line == "```")
        .skip(1)
        .step_by(2)
        .nth(number.get() - 1)
        .ok_or_else(|| format!("no code block {number}"))?;

    // The converter inserts a separator newline before the closing fence.
    let sample = block.strip_suffix(&[""]).unwrap_or(block);
    if sample.is_empty() {
        return Err(format!("code block {number} is empty").into());
    }
    for line in sample {
        println!("{line}");
    }
    Ok(())
}
