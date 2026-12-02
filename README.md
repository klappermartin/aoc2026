# Advent of Code 2026

Enter `devenv shell` from the repository root (or use `direnv allow`). The
locked environment provides Rust, Cargo, rustfmt, Clippy, rust-analyzer, and
[`aoc-cli`](https://github.com/scarvalhojr/aoc-cli).

```sh
just sample 01    # extract the first sample block into inputs/day01-test.txt
just run 01 test  # try the sample before your personal input
just download 01  # fetch inputs/day01-input.txt
just run 01 input # run with the local inputs/day01-input.txt
just fmt          # apply formatting
just check        # verify formatting, lint all targets, and run tests
```

`just sample 01` pipes the puzzle Markdown from `aoc download` directly into
`examples/sample.rs`, replacing `inputs/day01-test.txt` with the selected block.
Code blocks are numbered in page order and can be inputs,
diagrams, or worked examples. To try the second block, use `just sample 01 2`
and `just run 01 test`. If the example is only in the prose, save it in
`inputs/day01-test.txt` yourself.

To print a block directly from an `aoc-cli` Markdown file:

```sh
cargo run --quiet --example sample -- 2 < puzzle.md
```

`just run 02 test 1` runs only Day 2, Part 1 on the sample. Use `just run 02 input 1`
to preview your personal answer, then `just submit 02 1` to run it again and submit
its stdout if the run succeeds. Use `just submit 02 2` for Part 2.

For each new `src/bin/dayNN.rs`, call `aoc2026::run(part1, part2)` from `main`
as in `day01.rs`. With a part argument the binary prints only that answer;
send any debug messages to stderr (e.g. `eprintln!`).

Before your first puzzle or input download or answer submission, log in to adventofcode.com. In your browser's
developer tools, find the `session` cookie for that site and save just its
value in `~/.adventofcode.session` (`chmod 600 ~/.adventofcode.session`).
Existing inputs and local samples work without a cookie or network access.
