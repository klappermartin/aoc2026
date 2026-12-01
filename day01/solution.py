import argparse
import math
import sys
from collections import Counter


def part1(input_data: str) -> int:
    top_three = Counter(input_data.splitlines()).most_common(3)
    return math.prod(int(val) for val, _ in top_three)

def part2(input_data: str) -> int:
    counts = Counter(input_data.splitlines())
    least_common = sorted(counts, key=lambda val: counts[val])[:3]
    return math.prod(map(int, least_common))

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--part", choices=[1, 2], type=int, required=True)

    args = parser.parse_args()

    input_data = sys.stdin.read()

    if args.part == 1:
        res = part1(input_data)
        print(res)
    else:
        res = part2(input_data)
        print(res)
