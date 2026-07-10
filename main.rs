use std::io::{self, BufRead, Write, BufWriter};

fn hanoi(n: u32, from: u32, to: u32, aux: u32, moves: &mut Vec<(u32, u32)>) {
    if n == 1 {
        moves.push((from, to));
        return;
    }
    hanoi(n - 1, from, aux, to, moves);
    moves.push((from, to));
    hanoi(n - 1, aux, to, from, moves);
}

fn main() {
    let stdin = io::stdin();
    let n: u32 = stdin.lock().lines().next().unwrap().unwrap().trim().parse().unwrap();

    let total_moves = (1u64 << n) - 1;
    let mut moves: Vec<(u32, u32)> = Vec::with_capacity(total_moves as usize);

    hanoi(n, 1, 3, 2, &mut moves);

    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());

    writeln!(out, "{}", total_moves).unwrap();
    for (a, b) in moves {
        writeln!(out, "{} {}", a, b).unwrap();
    }
}