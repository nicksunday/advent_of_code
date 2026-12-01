use std::env;
use std::fs;
use std::path::Path;

use counter::Counter;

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

fn part1(input: &str) -> i128 {

    let counter: Counter<&str> = input.split_whitespace().collect::<Counter<_>>();
    let mut total: i128 = 1;
    for object in counter.k_most_common_ordered(3) {
        total *= object.0.parse::<i128>().unwrap();
    }
    total
}

fn part2(input: &str) -> i128 {
    
    let counter: Counter<&str> = input.split_whitespace().collect::<Counter<_>>();
    let mut total: i128 = 1;
    for object in counter.most_common_ordered().into_iter().rev().take(3) {
        total *= object.0.parse::<i128>().unwrap();
    }
    total
}
