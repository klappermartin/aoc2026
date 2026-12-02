default:
    @just --list

# Run both parts, or pass 1 or 2 to print just that answer.
run $day $file $part="":
    cargo run --quiet --bin "day$day" -- ${part:+"$part"} < "inputs/day$day-$file.txt"

# Download the day's puzzle input to inputs/dayNN-input.txt.
download $day:
    mkdir -p inputs
    aoc download --year 2026 --day "$day" --input-only --input-file "inputs/day$day-input.txt"

# Extract a sample from the puzzle Markdown (1-based code block).
[arg("day", pattern="0[1-9]|1[0-2]")]
[arg("block", pattern="[1-9][0-9]*")]
sample $day $block="1":
    #!/usr/bin/env bash
    set -eu
    puzzle="inputs/day$day.md"
    sample="inputs/day$day-test.txt"
    if [[ $block != 1 ]]; then sample="inputs/day$day-test-$block.txt"; fi
    if [[ -f $sample ]]; then echo "Using existing $sample"; exit 0; fi

    mkdir -p inputs
    if [[ ! -f $puzzle ]]; then
        aoc download --year 2026 --day "$day" --puzzle-only --puzzle-file "$puzzle"
    fi
    tmp=$(mktemp "$sample.XXXXXX")
    trap 'rm -f "$tmp"' EXIT
    cargo run --quiet --example sample -- "$block" < "$puzzle" > "$tmp"
    ln "$tmp" "$sample"

# Run one part against the personal input and submit its answer.
submit $day $part:
    #!/usr/bin/env bash
    set -eu
    if [[ $part != 1 && $part != 2 ]]; then
        echo "Part must be 1 or 2." >&2
        exit 1
    fi
    answer=$(just run "$day" input "$part")
    if [[ ! $answer =~ [^[:space:]] || $answer == *$'\n'* ]]; then
        echo "Expected one nonblank answer on stdout; write diagnostics to stderr." >&2
        exit 1
    fi
    exec aoc submit --year 2026 --day "$day" -- "$part" "$answer"

fmt:
    cargo fmt --all

lint:
    cargo clippy --all-targets -- -D warnings

test:
    cargo test --all-targets

# Check formatting, lint, and run tests.
check:
    cargo fmt --all -- --check
    just lint
    just test
