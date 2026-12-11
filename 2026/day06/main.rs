use std::collections::HashMap;
use std::collections::HashSet;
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

fn part1(input: &str) -> u32 {
    let mut node_graph: HashMap<u32, HashSet<u32>> = HashMap::new();

    for line in input.lines() {
        let (node, neighbors) = line
            .split_once('-')
            .expect("Malformed line");

        let node_id = node.parse().expect("Error paring node_id");
        for neighbor in neighbors.split(',') {
            let neighbor_id = neighbor.parse().expect("Error parsing neighbor_id");
            node_graph.entry(node_id).or_default().insert(neighbor_id);
            node_graph.entry(neighbor_id).or_default().insert(node_id);
        }

    }
    
    while node_graph.len() > 1 {
        let outer_ring: Vec<u32> = node_graph
            .iter()
            .filter(|(_, neighbors)| neighbors.len() <= 3)
            .map(|(&id, _)| id)
            .collect();

        for id in outer_ring {
            if let Some(neighbors) = node_graph.remove(&id) {
                for n in neighbors {
                    if let Some(n_set) = node_graph.get_mut(&n) {
                        n_set.remove(&id);
                    }
                }
            }
        }
    }
    let center_node: u32 = node_graph.into_keys().next().expect("Error getting center.");
    center_node
}

fn part2(_input: &str) -> usize {
    0
}

