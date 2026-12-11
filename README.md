# Advent of Code 2026

Solutions for [Advent of Code 2026](https://adventofcode.com/2026) written in **Rust** (2024 edition), paired with lightweight **Python (`uv`)** scripts to scaffold each day's puzzle and track star progress.

## Progress

**Total Stars:** 18 / 24 ⭐

| Day | 01 | 02 | 03 | 04 | 05 | 06 | 07 | 08 | 09 | 10 | 11 | 12 |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| Stars | ⭐<br>⭐ | ⭐<br>⭐ | ⭐<br>⭐ | ⭐<br>⭐ | ⭐<br>⭐ | ⭐<br>⭐ | ⭐<br>⭐ | ⭐<br>⭐ |  |  | ⭐<br>⭐ |  |


## Prerequisites

- **Rust** toolchain with Cargo (supporting Rust Edition 2024 / `rustc >= 1.85`)
- **[uv](https://docs.astral.sh/uv/)** (Python `>= 3.13` as configured in `pyproject.toml`)

## Quick Start

### 1. Scaffold a New Day

Use `generate.py` with a two-digit day identifier (`d<xx>`, matching `d\d{2}`):

```bash
uv run generate.py d01
```

This automatically:
1. Creates `inputs/d<xx>/test.txt` and `inputs/d<xx>/main.txt` as empty files.
2. Creates `src/days/d<xx>.rs` with `part_01` and `part_02` starter stubs (exits with an error if the file already exists).
3. Registers `pub mod d<xx>;` in `src/days/mod.rs`.
4. Injects the CLI dispatch arm and unit test into `src/main.rs` using the `// [DAYS_MATCH]` and `// [DAYS_TEST]` markers.

### 2. Add Puzzle Inputs

- Paste the problem's sample input into `inputs/d<xx>/test.txt`.
- Paste your personal puzzle input into `inputs/d<xx>/main.txt`.

> `inputs/*/main.txt` is excluded in `.gitignore` to keep personal puzzle inputs private per the Advent of Code creator's request.

### 3. Run & Test

A Cargo alias `t` is defined in `.cargo/config.toml` as `test --bin aoc_2026 -- --nocapture`, so `println!` debug output is visible during test runs.

| Task | Command |
| :--- | :--- |
| Run sample input test for one day | `cargo t d<xx>` |
| Run sample input tests for all days | `cargo t` |
| Run personal input (`main.txt`) for one day | `cargo r d<xx>` |
| Run personal input in release mode | `cargo run --release -- d<xx>` |


### 4. Update Score 
Update a day's star count (`0`, `1`, or `2`) with:

```bash
uv run update_score.py d<xx> <0|1|2>
```

## Project Structure

| Path | Purpose |
| :--- | :--- |
| `Cargo.toml` / `Cargo.lock` | Rust package manifest (`aoc_2026`, edition `2024`) and lockfile |
| `pyproject.toml` / `uv.lock` | Python project manifest (`aoc-2026`, Python `>= 3.13`) and `uv` lockfile |
| `.cargo/config.toml` | Defines the `cargo t` test alias with `--nocapture` |
| `.gitignore` | Ignores `/target/`, `.venv/`, editor/OS files, and `inputs/*/main.txt` |
| `generate.py` | CLI generator that scaffolds a new day and wires it into `src/` |
| `update_score.py` | CLI script to update a day's stars and total score in `README.md` |
| `src/main.rs` | CLI runner (`run_day`) and per-day `#[test]` suite |
| `src/lib.rs` | Shared helpers exported by `aoc_2026` (e.g., `parse_input`) |
| `src/days/mod.rs` | Module registry exposing each `d<xx>` solution module |
| `src/days/d<xx>.rs` | Daily solution module implementing `part_01` and `part_02` |
| `inputs/d<xx>/test.txt` | Sample/example input used by `cargo t` (tracked in Git) |
| `inputs/d<xx>/main.txt` | Personal puzzle input used by `cargo run` (gitignored) |

## Architecture & Conventions

- **Day Module Interface**: Each `src/days/d<xx>.rs` file imports `aoc_2026::*` and exposes two public functions:
  ```rust
  pub fn part_01(input: &str) -> usize
  pub fn part_02(input: &str) -> usize
  ```
- **Shared Utilities (`src/lib.rs`)**: `parse_input(input: &str) -> Vec<&str>` trims trailing whitespace and splits input into lines. Add any reusable parsing, grid, or math helpers here so they are available across all days.
- **Generator Markers (`src/main.rs`)**: `generate.py` relies on the `// [DAYS_MATCH]` and `// [DAYS_TEST]` comments in `src/main.rs` to insert new days. Keep both markers intact when editing `src/main.rs` manually.
- **Input Resolution**: `run_day(day, file)` reads from `inputs/{day}/{file}` relative to the repository root, so always invoke `cargo` commands from the project root directory.
