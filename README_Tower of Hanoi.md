# Tower of Hanoi

A Rust implementation of the classic Tower of Hanoi puzzle, solved using a recursive divide-and-conquer algorithm.

## Overview

Tower of Hanoi is a mathematical puzzle involving three pegs and a stack of disks of different sizes. The goal is to move the entire stack from the source peg to the destination peg, obeying these rules:

- Only one disk may be moved at a time.
- Each move takes the top disk from one stack and places it on top of another stack (or an empty peg).
- A larger disk may never be placed on top of a smaller disk.

This program computes and prints the optimal sequence of moves for `n` disks, requiring the minimum possible `2^n - 1` moves.

## Features

- Recursive solver implementing the standard Hanoi strategy
- Step-by-step move output (`Move disk X from peg A to peg C`)
- Move counter to verify optimality (`2^n - 1`)
- Input validation for the number of disks
- Unit tests covering base cases and recursive correctness

## How It Works

The recursive algorithm breaks the problem into three steps:

1. Move the top `n - 1` disks from the source peg to the auxiliary peg.
2. Move the largest remaining disk from the source peg to the destination peg.
3. Move the `n - 1` disks from the auxiliary peg to the destination peg.

This repeats recursively until the base case of a single disk is reached, which can be moved directly.

## Project Structure

```
tower-of-hanoi/
├── Cargo.toml
├── src/
│   ├── main.rs      # CLI entry point
│   └── lib.rs       # Core solver logic
└── tests/
    └── integration_tests.rs
```

## Usage

Clone the repository and run with Cargo, passing the number of disks as an argument:

```bash
git clone <repo-url>
cd tower-of-hanoi
cargo run -- 4
```

Example output:

```
Move disk 1 from A to C
Move disk 2 from A to B
Move disk 1 from C to B
Move disk 3 from A to C
Move disk 1 from B to A
Move disk 2 from B to C
Move disk 1 from A to C

Total moves: 7
```

## Running Tests

```bash
cargo test
```

## Tech Stack

- **Language:** Rust
- **Build tool:** Cargo

## Author

Mariam Abdalla — B.Sc. Health Informatics, Technische Hochschule Deggendorf (European Campus Rottal-Inn)
