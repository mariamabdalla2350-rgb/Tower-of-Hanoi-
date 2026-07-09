# Tower of Hanoi

A Rust implementation of the classic Tower of Hanoi puzzle, solved using a recursive divide-and-conquer algorithm.

## Overview
This project solves the Tower of Hanoi problem for N disks, generating the optimal sequence of moves needed to transfer all disks from the source peg to the destination peg, following the rules:
- Only one disk can be moved at a time
- A disk can only be placed on top of a larger disk (or an empty peg)
- All disks start stacked on the source peg in decreasing size order

## Features
- Recursive solver with O(2^n - 1) minimum moves
- Move-by-move output showing each disk transfer
- Peg state tracking after every move
- Input validation for number of disks
- Unit tests covering base cases and recursive correctness

## How it works
The algorithm follows the standard recursive strategy:
1. Move the top `n-1` disks from source to the auxiliary peg
2. Move the largest disk from source to destination
3. Move the `n-1` disks from auxiliary to destination

## Usage
```bash
cargo run -- <number_of_disks>
```

## Project structure# Tower-of-Hanoi-
Tower of Hanoi solver implemented in Rust — recursive algorithm with move tracking and CLI visualization.
