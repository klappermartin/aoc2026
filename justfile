default:
    @just --list

# Download the sample and input, create the day's solution, then read the puzzle.
begin $day:
    @{{assert(path_exists('src/bin/day' + day + '.rs') == 'false', 'Solution already exists for day ' + day)}}
    @{{assert(path_exists('inputs/day' + day + '-test.txt') == 'false', 'Sample already exists for day ' + day)}}
    @{{assert(path_exists('inputs/day' + day + '-input.txt') == 'false', 'Input already exists for day ' + day)}}
    just sample "$day"
    just download "$day"
    cp templates/day.rs "src/bin/day$day.rs"
    just read "$day"

# Run both parts, or pass 1 or 2 to print just that answer.
run $day $file $part="":
    cargo run --quiet --bin "day$day" -- ${part:+"$part"} < "inputs/day$day-$file.txt"

# Read the puzzle statement (defaults to the latest unlocked day during Advent).
read $day="":
    secretspec run --reason "Read puzzle statement" -- \
        aoc read --year 2026 ${day:+--day "$day"}

# Download the day's puzzle input to inputs/dayNN-input.txt.
download $day:
    mkdir -p inputs
    secretspec run --reason "Download puzzle input" -- \
        aoc download --year 2026 --day "$day" --input-only --overwrite --input-file "inputs/day$day-input.txt"

sample_work := "target/sample-" + uuid()

# Download the puzzle and extract a sample (1-based code block).
sample day block="1":
    mkdir -p inputs {{sample_work}}
    secretspec run --reason "Fetch puzzle statement for sample extraction" -- \
        aoc download --year 2026 --day {{quote(day)}} --puzzle-only --overwrite --puzzle-file {{sample_work}}/puzzle.md
    cargo run --quiet --example sample -- {{quote(block)}} < {{sample_work}}/puzzle.md > {{sample_work}}/sample.txt
    mv {{sample_work}}/sample.txt inputs/day{{quote(day)}}-test.txt
    rm -r {{sample_work}}

# Run one part against the personal input and submit its answer.
submit day part:
    answer=$(just run {{quote(day)}} input {{quote(part)}}) && \
        secretspec run --reason "Submit puzzle answer" -- \
        aoc submit --year 2026 --day {{quote(day)}} -- {{quote(part)}} "$answer"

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
