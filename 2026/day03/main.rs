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
    let max_y = input.trim().lines().count();
    let max_x = input.trim().lines().next().unwrap().chars().count();
    // println!("X: {}, Y {}", max_x, max_y);
    let tree_map: Vec<Vec<char>> = input
        .trim()
        .lines()
        .map(|s| s.chars().collect())
        .collect();

    let mut total = 0;

    for y in 0..max_y {
        for x in 0..max_x {
            if tree_map[y][x] == '#' {
                for tr_x in (x + 1)..max_x {
                    if tree_map[y][tr_x] == '#' {
                        let distance = tr_x - x;
                        let bl = tree_map.get(y + distance).and_then(|row| row.get(x)) == Some(&'#');
                        let br = tree_map.get(y + distance).and_then(|row| row.get(tr_x)) == Some(&'#');
                        if bl && br {
                            total += 1;
                        }
                    }
                }
            }
        }
    }
    total
}

fn part2(input: &str) -> usize {
    let max_y = input.trim().lines().count();
    let max_x = input.trim().lines().next().unwrap().chars().count();
    // println!("X: {}, Y {}", max_x, max_y);
    let tree_map: Vec<Vec<char>> = input
        .trim()
        .lines()
        .map(|s| s.chars().collect())
        .collect();

    let mut total = 0;

    for y in 0..max_y {
        for x in 0..max_x {
            if tree_map[y][x] == '#' {
                for tr_y in y..max_y {
                    for tr_x in (x + 1)..max_x {
                        if tree_map[tr_y][tr_x] == '#' {
                            let dx = tr_x - x;
                            let dy = tr_y - y;

                            let bl = x
                                .checked_sub(dy)
                                .and_then(
                                    |bx| tree_map.get(y + dx).and_then(|row| row.get(bx))
                                ) == Some(&'#');
                            let br = tr_x
                                .checked_sub(dy)
                                .and_then(
                                    |bx| tree_map.get(tr_y + dx).and_then(|row| row.get(bx))
                                ) == Some(&'#');

                            if bl && br {
                                total += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! part1_tests {
        ($($name:ident: $file:literal => $expected:expr),* $(,)?) => {
            $(
                #[test]
                fn $name() {
                    assert_eq!(part1(include_str!($file)), $expected);
                }
            )*
        };
    }

    part1_tests! {
        part1_example01: "example01.input.txt" => 1,
        part1_example02: "example02.input.txt" => 1,
        part1_example03: "example03.input.txt" => 1,
        part1_example04: "example04.input.txt" => 1,
        part1_example05: "example05.input.txt" => 2,
        part1_example06: "example06.input.txt" => 2,
        part1_example07: "example07.input.txt" => 2,
        part1_example08: "example08.input.txt" => 2,
        part1_example09: "example09.input.txt" => 5,
        part1_example10: "example10.input.txt" => 30,
    }

    macro_rules! part2_tests {
        ($($name:ident: $file:literal => $expected:expr),* $(,)?) => {
            $(
                #[test]
                fn $name() {
                    assert_eq!(part2(include_str!($file)), $expected);
                }
            )*
        };
    }

    part2_tests! {
        part2_example11: "example11.input.txt" => 1,
        part2_example12: "example12.input.txt" => 1,
        part2_example13: "example13.input.txt" => 1,
        part2_example14: "example14.input.txt" => 1,
        part2_example15: "example15.input.txt" => 6,
        part2_example16: "example16.input.txt" => 6,
        part2_example17: "example17.input.txt" => 5,
        part2_example18: "example18.input.txt" => 196,
    }
}

