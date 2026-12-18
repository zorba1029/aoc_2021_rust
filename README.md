# aoc_2021_rust

**English** | [한국어](README.ko.md)

[Advent of Code 2021](https://adventofcode.com/2021) solved in Rust, as a way of learning the language.
Days 1–18 are solved; Day 19 is a skeleton only.

Most days are kept the way they were worked out: first attempts, rewrites and faster versions sit side by side instead of being squashed into one final answer. The repository is a learning log more than a polished solution set.

## Who wrote what

| Part | Author |
|---|---|
| Day 1 – Day 17 puzzle solutions | Written by hand by the repository owner ([@zorba1029](https://github.com/zorba1029)), without AI assistance |
| Day 18 tokenizer (`tokenizer.rs`) | Written by hand by the repository owner |
| Day 18 solvers (`day18`, `day18a`, `day18b`, `day_18_flat.rs`) | Developed by Claude (Anthropic's AI assistant) |
| Terminal animations for Day 11, Day 14 and Day 18 (`animate.rs`, `*_anim` binaries) and their notes in `docs/` | Developed by Claude |

Claude appears in the contributor list because of the `Co-Authored-By` trailers on those commits. Its contribution is limited to the two rows above: **the Day 18 solvers and the optional animation tools**. No puzzle solution from Day 1 to Day 17 was written or co-written by Claude.

## Running

Each day is its own binary under `src/bin/`. Input paths are relative, so run from the repository root. Output goes through `log`, so set `RUST_LOG`:

```bash
RUST_LOG=info cargo run --bin day01
```

```bash
RUST_LOG=info cargo run --release --bin day15
```

Binaries: `day01` … `day19`, plus `day18a`, `day18b`, `day18_flat` and the animations `day11_anim`, `day14_anim`, `day18_anim`, `day18_tree_anim`.

Which input a day reads (sample or the real puzzle input) and which variant it runs are chosen by commenting lines in or out in the source, e.g. `let filename = "input/day_18-sample-1.txt";` in the day's module and the calls in `src/bin/dayNN.rs`.

Unit tests exist for the Day 18 flat solver and the Day 18 animation engine:

```bash
cargo test
```

## Layout

```
src/
  lib.rs            library root (advent, utils)
  utils.rs          read_file helper
  advent/dayNN/     one module per day; variants live next to each other
  bin/dayNN.rs      thin entry point per day
input/              puzzle inputs and samples (day_N-input.txt, day_N-sample*.txt)
docs/               notes on the Day 11 / 14 / 18 animations (Korean)
questions/, doc/    puzzle statements and personal notes
```

Files in `src/advent/day16/` with a hyphen in the name (`day_16_part2-method1.rs`, …) and `day_8.rs-back` are archived attempts. They are not part of the module tree and are not compiled.

## Solutions

Each entry says what the program reads, what it does with it, and what it prints. "Part 1 / Part 2" are the two halves of each day's puzzle.

### Day 1 — Sonar Sweep

- **Input:** one sea-floor depth reading (integer) per line.
- **Processing:** Part 1 slides a window of 2 over the list and counts the pairs where the second value is larger. Part 2 compares sums of three consecutive readings; since two neighbouring sums share two values, it uses a window of 4 and compares the first and last element.
- **Output:** the number of increases, for each part. The same count is computed in several iterator styles (`for`, `fold`, `filter().count()`) as practice.

### Day 2 — Dive!

- **Input:** one command per line: `forward N`, `down N` or `up N`.
- **Processing:** Part 1 keeps a horizontal position and a depth; `forward` moves horizontally, `down`/`up` change the depth. Part 2 adds an `aim`: `down`/`up` change the aim, and `forward N` moves horizontally by N and deepens by `aim × N`.
- **Output:** `horizontal × depth` for each part.

### Day 3 — Binary Diagnostic

- **Input:** binary strings of equal width, one per line.
- **Processing:** Part 1 counts the 1s and 0s in each column; the most common bits form the gamma rate, the least common bits the epsilon rate. Part 2 filters the list column by column, keeping the lines with the most common bit (oxygen generator rating) or the least common bit (CO2 scrubber rating) until one line is left.
- **Output:** Part 1: `gamma × epsilon` (power consumption). Part 2: `oxygen × CO2` (life support rating).

### Day 4 — Giant Squid

- **Input:** first line is the comma-separated list of drawn numbers; then 5×5 bingo boards separated by blank lines.
- **Processing:** each board is a `Board` struct (`board.rs`) holding its values and a mark for each cell. Numbers are drawn in order and marked on every board; after each mark the board is checked for a completed row or column. Part 1 stops at the first board to win. Part 2 keeps drawing, records the order in which boards win, and takes the last one.
- **Output:** the score of that board: sum of its unmarked numbers × the number just drawn.

### Day 5 — Hydrothermal Venture

- **Input:** line segments written as `x1,y1 -> x2,y2`.
- **Processing:** builds a grid large enough for the biggest coordinates and adds 1 to every cell a segment covers. Part 1 draws only horizontal and vertical segments. Part 2 also draws 45° diagonals, stepping x and y together in whichever of the four directions the segment runs.
- **Output:** the number of grid cells covered by two or more segments.

### Day 6 — Lanternfish

- **Input:** one line of comma-separated timer values (0–8), one per fish.
- **Processing:** instead of keeping a list of fish, it keeps a table of how many fish have each timer value. Each day the table shifts down by one; the fish at 0 restart at 6 and add the same number of new fish at 8. An older version that simulates every fish individually is kept as `day_6_part_two_old`.
- **Output:** the total number of fish after 80 days and after 256 days.

### Day 7 — The Treachery of Whales

- **Input:** one line of comma-separated horizontal positions, one per crab.
- **Processing:** for each candidate position, sums the fuel all crabs need to reach it and takes the minimum. Part 1 costs 1 fuel per step (`|a − b|`). Part 2 costs 1 + 2 + … + n for n steps. Several equivalent versions of the distance function are kept for comparison.
- **Output:** the cheapest alignment position and the total fuel for it.

### Day 8 — Seven Segment Search

- **Input:** each line has ten scrambled segment patterns, a `|`, then four output patterns.
- **Processing:** Part 1 counts output patterns whose length is unique (2, 3, 4 or 7 segments, i.e. digits 1, 7, 4, 8). Part 2 works out the wiring for each line: starting from the unique-length patterns it deduces which letter drives each of the seven segments A–G, then decodes each output pattern against a bitmap template of the ten digits. `day_8_a.rs` is an alternative version of the same idea.
- **Output:** Part 1: the count of 1/4/7/8 digits. Part 2: the sum of all four-digit output values.

### Day 9 — Smoke Basin

- **Input:** a grid of digits 0–9 (a height map).
- **Processing:** marks every cell that is lower than all of its up/down/left/right neighbours, handling corners and edges case by case. Part 2 grows a basin from each low point with a recursive fill that spreads to neighbours below height 9 and marks visited cells.
- **Output:** Part 1: the sum of `height + 1` over all low points. Part 2: the product of the three largest basin sizes.

### Day 10 — Syntax Scoring

- **Input:** lines made of the brackets `( ) [ ] { } < >`.
- **Processing:** each line is run through a stack: opening brackets are pushed, closing brackets must match the top. Part 1 finds the first wrong closing bracket on each corrupted line. Part 2 drops the corrupted lines, builds the missing closing sequence for each incomplete line from what is left on the stack, and scores it.
- **Output:** Part 1: the total syntax error score (3 / 57 / 1197 / 25137 per bracket type). Part 2: the middle value of the sorted completion scores.

### Day 11 — Dumbo Octopus

- **Input:** a 10×10 grid of energy levels 0–9.
- **Processing:** each step adds 1 to every cell. Any cell above 9 flashes, which adds 1 to its eight neighbours, and this repeats until no new cell flashes; flashed cells reset to 0. Each cell flashes at most once per step.
- **Output:** Part 1: the total number of flashes after 100 steps. Part 2: the first step on which every octopus flashes at once. The grid is logged at each step; `day11_anim` shows the same process as an animation.

### Day 12 — Passage Pathing

- **Input:** cave connections such as `start-A`, `A-b`, `b-end`. Uppercase names are big caves, lowercase are small.
- **Processing:** cave names are mapped to indices and stored in an adjacency matrix (`PathMatrix`). A depth-first search enumerates every path from `start` to `end`. Part 1 allows each small cave once per path. Part 2 allows one small cave (not `start` or `end`) to be visited twice. The two rules are separate traits, `DFSAllPath` and `AllPathSmallTwice`. `day_12_old.rs` and `day_12_2nd.rs` are earlier iterations.
- **Output:** the number of distinct paths, for each part.

### Day 13 — Transparent Origami

- **Input:** dot coordinates `x,y`, a blank line, then fold instructions `fold along x=N` or `fold along y=N`.
- **Processing:** the dots are placed on a 2D grid. A fold along `y` copies the bottom half onto the top half mirrored, a fold along `x` does the same from right to left, and overlapping dots merge.
- **Output:** Part 1: the number of visible dots after the first fold. Part 2: the grid after all folds, printed so that the eight capital letters it forms can be read.

### Day 14 — Extended Polymerization

- **Input:** a polymer template such as `NNCB`, a blank line, then insertion rules such as `CH -> B`.
- **Processing:** every step inserts a letter between each adjacent pair. Building the actual string works for 10 steps but its length doubles each step, so 40 steps is out of reach. The final version (`day_14_6th`) keeps only a count per pair: a pair `AB` with rule `AB -> C` becomes that many `AC` and `CB` pairs. Letter counts are then recovered from the pair counts. The directory keeps the whole path there: naive string building (`day_14`), recursive and rule-expansion attempts (`2nd`–`4th`), first pair-counting attempts (`5th_*`), and the working version (`6th`). `day_14_7th_uncle` is a compact reference version.
- **Output:** the count of the most common letter minus the count of the least common, after 10 steps and after 40 steps, plus elapsed time.

### Day 15 — Chiton

- **Input:** a square grid of risk levels 1–9.
- **Processing:** Dijkstra's shortest path from the top-left to the bottom-right cell, where entering a cell costs its risk level. Part 2 first expands the map to 5×5 tiles, each tile's risk raised by its distance from the original and wrapped from 9 back to 1. `day_15_part1` / `part2` pick the next node by scanning a `HashMap`; the `*_faster` versions use a priority queue.
- **Output:** the lowest total risk of any path, for each part (and the loop count as a rough measure of work).

### Day 16 — Packet Decoder

- **Input:** one line of hexadecimal: a transmission in the BITS format.
- **Processing:** the hex is converted to a bit string and parsed as nested packets. Each packet has a 3-bit version and a 3-bit type; type 4 is a literal number in 5-bit groups, the others are operators whose sub-packets are given either by total bit length or by count. Part 2 evaluates the operators (sum, product, minimum, maximum, greater-than, less-than, equal) using an explicit stack of `OperationEvalRecord`s instead of recursion. The hyphenated files in the directory are earlier attempts at this evaluator.
- **Output:** Part 1: the sum of all packet version numbers. Part 2: the value of the outermost packet.

### Day 17 — Trick Shot

- **Input:** one line, `target area: x=A..B, y=C..D`.
- **Processing:** tries every initial velocity in a bounded range and simulates the probe step by step (drag reduces x velocity towards 0, gravity reduces y velocity by 1) until it lands in the target area or overshoots it.
- **Output:** Part 1: the highest y position reached by any shot that hits. Part 2: the number of distinct initial velocities that hit.

### Day 18 — Snailfish

- **Input:** one snailfish number per line: nested pairs such as `[[1,2],[[3,4],5]]`.
- **Processing:** adding two numbers wraps them in a new pair and then *reduces* the result: a pair nested four levels deep explodes (its values are added to the nearest numbers on the left and right and the pair becomes 0), otherwise a number of 10 or more splits into a pair, and this repeats until neither applies. The magnitude of a pair is `3 × left + 2 × right`, applied recursively. Four solvers implement this in different ways; see the table below.
- **Output:** Part 1: the magnitude of the sum of all lines in order. Part 2: the largest magnitude from adding any two different lines (in either order).

#### Day 18 variants

| Binary | Code | Approach |
|---|---|---|
| `day18` | `day18/day_18.rs`, `tree_handler.rs` | `Rc<RefCell>` binary tree; explode passes left/right carries back up the recursion. Parts 1 and 2 |
| `day18a` | `day18a/` | Earlier version of the same tree solver, Part 1 only |
| `day18b` | `day18b/day_18b.rs` | Single-file tree with `Weak` parent pointers; neighbours found by walking up and down. Parts 1 and 2 |
| `day18_flat` | `day18/day_18_flat.rs` | No tree: a flat list of `(value, depth)` leaves, where explode touches adjacent indices only. Parts 1 and 2, with unit tests |

The tokenizer shared by the tree solvers (`tokenizer.rs`) was written by the repository owner; the rest of Day 18 was developed by Claude.

### Day 19 — Beacon Scanner

Skeleton only: it reads the input file and prints the part headers. Not solved yet.

## Animations

In-terminal visualizations (ANSI truecolor) of three puzzles. They are separate from the solutions and optional.

```bash
cargo run --release --bin day11_anim
```

```bash
cargo run --release --bin day14_anim -- input 40 a step
```

```bash
cargo run --release --bin day18_tree_anim -- sample-1 2 b
```

| Binary | Shows | Notes |
|---|---|---|
| `day11_anim` | Flash cascades spreading across the octopus grid until they synchronize | [docs/day11-anim.md](docs/day11-anim.md) |
| `day14_anim` | Pair counts growing step by step, as bar columns or a heatmap matrix | [docs/day14-anim.md](docs/day14-anim.md) |
| `day18_anim`, `day18_tree_anim` | Explode/split reduction on the flat string, optionally with an indented or top-down tree | [docs/day18-anim.md](docs/day18-anim.md) |

Arguments are described in the header comment of each `src/bin/*_anim.rs`.

## Dependencies

`log` + `pretty_env_logger` (output), `regex`, `lazy_static`, `priority-queue` (Day 15). Formatting follows `rustfmt.toml` (`max_width = 120`).
