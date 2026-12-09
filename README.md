# Advent of Code 2026

Enter `devenv shell` from the repository root (or use `direnv allow`). The
locked environment provides Rust, Cargo, rustfmt, Clippy, rust-analyzer,
[`aoc-cli`](https://github.com/scarvalhojr/aoc-cli), and SecretSpec.

```sh
just begin 02     # fetch sample and input, create src/bin/day02.rs, then read the puzzle
just read 01      # read Day 1; omit the day to use aoc-cli's default
just sample 01    # extract the first sample block into inputs/day01-test.txt
just run 01 test  # try the sample before your personal input
just download 01  # fetch inputs/day01-input.txt
just run 01 input # run with the local inputs/day01-input.txt
just fmt          # apply formatting
just check        # verify formatting, lint all targets, and run tests
```

`just sample 01` downloads the puzzle Markdown and extracts the selected block
with `examples/sample.rs`. It replaces `inputs/day01-test.txt` only on success.
Code blocks are numbered in page order and can be inputs,
diagrams, or worked examples. To try the second block, use `just sample 01 2`
and `just run 01 test`. If the example is only in the prose, save it in
`inputs/day01-test.txt` yourself.

`just begin 01` stops before downloading if `src/bin/day01.rs` already exists.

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

## Session token setup

`just read`, `just download`, `just sample`, and `just submit` use [SecretSpec](https://secretspec.dev/)
to pass your session cookie to `aoc`. Running solutions on local inputs and
running `just check` work without a cookie or network access.

**macOS or Linux desktop:** Log in to [Advent of Code](https://adventofcode.com/)
and find the site's `session` cookie in your browser's developer tools. From
the repository root, run:

```sh
secretspec set ADVENT_OF_CODE_SESSION --provider keyring
```

Paste only the cookie value (without `session=`) at the prompt. SecretSpec
stores it in macOS Keychain or, on Linux, in a running, unlocked Secret Service
keyring such as GNOME Keyring. Then use `just download 01` as usual. To replace
an expired cookie, run the same `secretspec set` command again.

**Headless Linux or CI:** Supply `ADVENT_OF_CODE_SESSION` as an environment
variable from your secret store and select the `env` provider:

```sh
SECRETSPEC_PROVIDER=env just download 01
```

The same override works for `just read`, `just sample`, and `just submit`.
