use std::collections::HashMap;
use std::fmt::format;
use std::fs::read_to_string;

const INPUT_FILE_NAME: &str = "/input.txt";
const SAMPLE_FILE_NAME: &str = "/sample.txt";

fn main() {
    let path = format!("{}{}", env!("CARGO_MANIFEST_DIR"), INPUT_FILE_NAME);
    dbg!(&path);
    let input = read_to_string(path).expect("failed to read input.txt");
    println!("Part 1: {}", part1(&input));
}

fn part1(input: &str) -> i64 {
    let mut results_map = HashMap::new();
    for line in input.lines() {
        let num: i32 = line.parse().unwrap();
        let count = results_map.get(&num);
        match count {
            Some(n) => results_map.insert(num, n+1),
            None => results_map.insert(num, 1)
        };
    }
    let mut top = [(0,0), (0,0), (0,0)];

    for entry in results_map {
        if entry.1 > top[0].1 {
            top[0] = (entry.0, entry.1);
            top.sort_by_key(|k| k.1);
        }
    }
    (top[0].0 * top[1].0 * top[2].0) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_sample() {
        let sample_path = format!("{}{}", env!("CARGO_MANIFEST_DIR"), SAMPLE_FILE_NAME);
        let input = read_to_string(sample_path).expect("Failed to read sample file");

        assert_eq!(part1(&input), 186276);
    }
}
