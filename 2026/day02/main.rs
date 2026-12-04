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

fn part1(input: &str) -> usize {
    
    let mut waypoints = "oygbvr".chars().cycle().enumerate();

    let mut last_pos = 0;
    let mut total = 1;

    for target in input.trim().chars() {
        for (current_pos, w) in &mut waypoints {
            if w == target {
                // println!("Arg {}: Adding {}",target, current_pos - last_pos);
                total += current_pos - last_pos;
                last_pos = current_pos;
                break;
            }
        }
    }

    total

}

fn part2(input: &str) -> usize {
    let order = "rvbgyo";
    let mut chars: Vec<char> = input.trim().chars().collect();
    chars.sort_by_key(|&c| order.find(c).unwrap_or(usize::MAX));
    let sorted: String = chars.into_iter().collect();

    part1(&sorted.to_string())

}

