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

fn simple_algo(password: &str, n: usize) -> String {
    let i = n - 1;
    let slice = password
        .get(i..(i + n))
        .unwrap_or_else(|| panic!("Unable to slice from {i} to {}", i + n));
    let reversed: String = slice.chars().rev().collect();
    format!("{password}{reversed}")
}

fn part1(input: &str) -> String {
    let mut lines = input.lines();
    let seed = lines
        .next()
        .and_then(|line| line.strip_prefix("Seed: "))
        .expect("Malformed seed");
    let start: usize = lines
        .next()
        .and_then(|line| line.strip_prefix("Password start: "))
        .expect("Malformed start")
        .parse::<usize>()
        .unwrap();
    let length = lines
        .next()
        .and_then(|line| line.strip_prefix("Password length: "))
        .expect("Malformed length")
        .parse::<usize>()
        .unwrap();

    let max_length: usize = dbg!(start + length - 1);

    let mut pw: String = seed.to_string();
    let mut n = 1;
    while pw.len() < max_length {
        pw = simple_algo(&pw, n);
        n += 1;
    }
    dbg!(&pw.len());
    pw.get(start - 1..max_length).expect("You messed up the range...").to_string()

}

fn part2(_input: &str) -> String {
    "unimplemented".to_string()
}

