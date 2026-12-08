use std::collections::HashMap;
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

fn find_target<'a>(
    target: &'a str,
    rules: &HashMap<&'a str, &'a str>,
    known_coordinates: &mut HashMap<&'a str, (i64, i64)>,
) -> (i64, i64) {

    if let Some(&coords) = known_coordinates.get(target) {
        return coords;
    }

    let rule = rules
        .get(target)
        .unwrap_or_else(|| panic!("Uknown target: {target}"));

    let coords = if let Some(rest) = rule.strip_prefix("between ") {
        let (a, b) = rest
            .split_once(" and ")
            .expect("Invalid 'between' format");

        let (ax, ay) = find_target(a.trim(), rules, known_coordinates);
        let (bx, by) = find_target(b.trim(), rules, known_coordinates);

        ((ax + bx) / 2, (ay + by) / 2)
    } else if let Some((offset_str, other_key)) = rule.split_once(" from ") {
        let (dx_str, dy_str) = offset_str
            .split_once(',')
            .expect("Invalid offset format");

        let dx: i64 = dx_str.trim().parse().expect("Invalid dx");
        let dy: i64 = dy_str.trim().parse().expect("Invalid dy");
        let (ox, oy) = find_target(other_key.trim(), rules, known_coordinates);

        (ox + dx, oy + dy)
    } else {
        panic!("What the hell happened for {target}: {rule}");
    };

    known_coordinates.insert(target, coords);
    coords
}

fn part1(input: &str) -> String {
    let mut known_coordinates: HashMap<&str, (i64, i64)> = input
        .lines()
        .filter_map(|s| {
            let (k, v) = s.split_once("is at ")?;
            let (x_str, y_str) = v.split_once(',')?;
            let x = x_str.trim().parse().ok()?;
            let y = y_str.trim().parse().ok()?;
            Some((k.trim(), (x, y)))
        })
        .collect();

    let relative_rules: HashMap<&str, &str> = input
        .lines()
        .filter_map(|s| {
            let (k, v) = s.split_once("is")?;
            let k = k.trim();
            if known_coordinates.contains_key(k) {
                return None;
            }
            Some((k, v.trim()))
        })
        .collect();

    // println!("{:?}", known_coordinates.iter());
    // println!("{:?}", relative_rules.iter());
    
    let (x, y) = find_target("SHOVEL", &relative_rules, &mut known_coordinates);
    format!("{},{}", x, y)
}

fn part2(input: &str) -> String {
    let mut known_coordinates: HashMap<&str, (i64, i64)> = input
        .lines()
        .filter_map(|s| {
            let (k, v) = s.split_once("is at ")?;
            let (x_str, y_str) = v.split_once(',')?;
            let x = x_str.trim().parse().ok()?;
            let y = y_str.trim().parse().ok()?;
            Some((k.trim(), (x, y)))
        })
        .collect();

    let relative_rules: HashMap<&str, &str> = input
        .lines()
        .filter_map(|s| {
            let (k, v) = s.split_once("is")?;
            let k = k.trim();
            if known_coordinates.contains_key(k) {
                return None;
            }
            Some((k, v.trim()))
        })
        .collect();

    // println!("{:?}", known_coordinates.iter());
    // println!("{:?}", relative_rules.iter());
    
    let (x, y) = find_target("X", &relative_rules, &mut known_coordinates);
    format!("{},{}", x, y)
}

