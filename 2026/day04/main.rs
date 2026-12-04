use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let arg = env::args().nth(1);
    let filename = match arg.as_deref() {
        Some(name) => format!("{name}.input.txt"),
        None => "input.txt".to_string(),
    };

    // Works whether invoked from the year root (via `just run`) or inside the day folder
    let day_dir = Path::new(file!()).parent().unwrap_or(Path::new("."));
    let input_path = day_dir.join(&filename);

    let input = fs::read_to_string(&input_path)
        .unwrap_or_else(|e| panic!("Failed to read {}: {e}", input_path.display()));

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

// const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn is_valid_sequence(barcode: &[u8], k: usize) -> bool {
    let mut seq = vec![None; k];
    for (i, &b) in barcode.iter().enumerate() {
        if b != b'?' {
            let slot = i % k;
            if seq[slot].is_none() {
                seq[slot] = Some(b);
            } else if seq[slot] == Some(b) {
                continue;
            } else {
                return false;
            }
        }
    }
    true
}

fn part1(input: &str) -> usize {
    let mut total = 0;
    for line in input.lines() {
        let barcode = line.as_bytes();
        if let Some(shortest_k) = (1..=barcode.len()).find(|&k| is_valid_sequence(barcode, k)) {
            total += shortest_k
        }
    }
    total
}

fn part2(input: &str) -> usize {
    let mut total = 0;
    let barcode: Vec<u8> = input
        .lines()
        .flat_map(|line| line.trim().bytes())
        .collect();
    if let Some(shortest_k) = (1..=barcode.len()).find(|&k| is_valid_sequence(&barcode, k)) {
        total += shortest_k
    }
    total
}

