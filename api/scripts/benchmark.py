"""Compare solver binaries on the same deterministic, legally played positions."""

import argparse
import json
import random
import re
import statistics
import subprocess
import time
from pathlib import Path


def fixture(size, placements, seed):
    board = [["n"] * size for _ in range(size)]
    a, b = size // 2 - 1, size // 2
    board[a][a] = board[b][b] = "w"
    board[a][b] = board[b][a] = "b"
    player = "b"
    rng = random.Random(seed)

    def legal_moves(color):
        opponent = "w" if color == "b" else "b"
        moves = []
        for row in range(size):
            for col in range(size):
                if board[row][col] != "n":
                    continue
                flips = []
                for dr in (-1, 0, 1):
                    for dc in (-1, 0, 1):
                        if dr == dc == 0:
                            continue
                        line = []
                        r, c = row + dr, col + dc
                        while 0 <= r < size and 0 <= c < size:
                            if board[r][c] != opponent:
                                if board[r][c] == color:
                                    flips.extend(line)
                                break
                            line.append((r, c))
                            r, c = r + dr, c + dc
                if flips:
                    moves.append((row, col, flips))
        return moves

    for _ in range(placements):
        moves = legal_moves(player)
        if not moves:
            player = "w" if player == "b" else "b"
            moves = legal_moves(player)
        if not moves:
            break
        row, col, flips = rng.choice(moves)
        board[row][col] = player
        for r, c in flips:
            board[r][c] = player
        player = "w" if player == "b" else "b"
    return {"N": size, "board": ["".join(row) for row in board]}


def measure(binary, target, repeats, max_states):
    durations = []
    result = None
    for _ in range(repeats):
        start = time.perf_counter()
        result = subprocess.run(
            [binary, "--max-states", str(max_states)],
            input=json.dumps(target), text=True, capture_output=True,
            timeout=120, check=False,
        )
        durations.append((time.perf_counter() - start) * 1000)
        if result.returncode not in (0, 1, 3):
            raise RuntimeError(result.stderr)
    states = re.search(r"展開 (\d+) 状態 / 保存 (\d+) 状態", result.stderr)
    turns = re.search(r"最短手順: (\d+) 手", result.stdout)
    symbolic = re.search(r"制約探索: 競合 (\d+) / 判断 (\d+) / 手数境界 (\d+) / 探索量 (\d+)", result.stderr)
    return {
        "median_ms": round(statistics.median(durations), 3),
        "status": result.returncode,
        "turns": int(turns[1]) if turns else None,
        "expanded": int(states[1]),
        "stored": int(states[2]),
        "work_units": int(symbolic[4]) if symbolic else int(states[2]),
        "sat_conflicts": int(symbolic[1]) if symbolic else 0,
        "sat_decisions": int(symbolic[2]) if symbolic else 0,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", default=str(Path(__file__).resolve().parents[2] / "target/release/othello-sequence"))
    parser.add_argument("--repeat", type=int, default=5)
    parser.add_argument("--max-states", type=int, default=100_000)
    parser.add_argument("--output")
    parser.add_argument("--large", action="store_true", help="benchmark 100x100 boards")
    parser.add_argument("--target", type=Path, help="benchmark one supplied JSON board")
    args = parser.parse_args()
    cases = [(4, 10, 7), (6, 12, 11), (8, 12, 11), (8, 18, 22), (8, 24, 33)]
    if args.large:
        cases = [(100, 12, 11), (100, 18, 22), (100, 24, 33)]
    results = {}
    if args.target:
        target = json.loads(args.target.read_text(encoding="utf-8"))
        results[args.target.stem] = measure(args.binary, target, args.repeat, args.max_states)
        print(json.dumps(results, indent=2), flush=True)
        cases = []
    for size, placements, seed in cases:
        name = f"{size}x{size}-{placements}-seed{seed}"
        results[name] = measure(
            args.binary, fixture(size, placements, seed), args.repeat, args.max_states
        )
        print(f"{name}: {json.dumps(results[name])}", flush=True)
    if args.large and not args.target:
        name = "100x100-full-black"
        target = {"N": 100, "board": ["b" * 100] * 100}
        results[name] = measure(args.binary, target, args.repeat, args.max_states)
        print(f"{name}: {json.dumps(results[name])}", flush=True)
    if args.output:
        with open(args.output, "w", encoding="utf-8") as output:
            json.dump(results, output, indent=2)


if __name__ == "__main__":
    main()
