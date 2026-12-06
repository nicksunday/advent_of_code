use std::collections::HashSet;
use std::collections::VecDeque;
use std::env;
use std::fs;
use std::path::Path;
use std::iter::repeat_n;

use itertools::Itertools;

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

fn mult_or_div(current_display: &str, button: &str) -> String {
    if current_display == "0" {
        return current_display.to_string();
    }

    let curr_num: i64 = current_display.parse().expect("How is this not a number");

    if let Some(num_str) = button.strip_prefix('/') {
        let divisor: i64 = num_str.parse().expect("Invalid divisor");
        (curr_num / divisor).to_string()
    } else if let Some(num_str) = button.strip_prefix('*') {
        let multiplier: i64 = num_str.parse().expect("Invalid multiplier");
        (curr_num * multiplier).to_string()
    } else {
        current_display.to_string()
    }

}

fn to_octal(current_display: &str) -> String {
    let display_num: i64 = current_display.parse().expect("Not a valid number");
    format!("{display_num:o}")
}

fn regular_number(current_display: &str, button: &str) -> String {
    if current_display == "0" {
        button.to_string()
    } else {
        format!("{current_display}{button}")
    }
}

fn parse_button(current_display: &str, button: &str) -> String {
    if let Some((x,  y)) = button.split_once("->") {
        current_display.replace(x, y)
    } else {
        match button {
            "oct" => to_octal(current_display),
            "bksp" => {
                let mut display = current_display.to_string();
                display.pop();
                if display.is_empty() { "0".to_string() } else { display }
            }
            b if b.chars().all(|c| c.is_ascii_digit()) => regular_number(current_display, button),
            _ => mult_or_div(current_display, button),
        }
    }

}

fn part1(input: &str) -> i64 {
    let mut numbers = HashSet::from([0_i64]);
    let buttons: Vec<&str> = input
        .split(']')
        .filter_map(|button| {
            button.trim().strip_prefix('[')
        })
        .collect();
    
    for k in 1..=3 {
        // for perm in buttons.iter().copied().permutations(k) {
        for perm in repeat_n(buttons.iter().copied(), k).multi_cartesian_product() {
            let mut display = String::from("0");
            for button in perm {
                display = parse_button(&display, button);
                if let Ok(val) = display.parse::<i64>() {
                    numbers.insert(val);
                }
            }
        }
    }
    // println!("{:?}", numbers);
    numbers.iter().sum()
}

fn parse_button_part2(current_display: &str, button: &str) -> String {
    let n = parse_button(current_display, button);
    if n.len() > 4 {
        return current_display.to_string();
    } else {
        n
    }
}

fn part2(input: &str) -> i64 {
    let buttons: Vec<&str> = input
        .split(']')
        .filter_map(|button| {
            button.trim().strip_prefix('[')
        })
        .collect();

    let mut seen: HashSet<String> = HashSet::new();
    let mut queue: VecDeque<String> = VecDeque::new();

    seen.insert("0".to_string());
    queue.push_back("0".to_string());

    while let Some(display) = queue.pop_front() {
        for &button in &buttons {
            let next = parse_button_part2(&display, button);
            if seen.insert(next.clone()) {
                queue.push_back(next);
            }
        }
    }

    let numbers: HashSet<i64> = seen
        .iter()
        .filter_map(|n| n.parse::<i64>().ok())
        .collect();

    // println!("{:?}", numbers.iter().sorted());
    numbers.iter().sum()
}
