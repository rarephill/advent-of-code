use std::collections::HashMap;
use std::fs::read_to_string;
use std::ops::Add;

const INPUT_FILE_NAME: &str = "/input.txt";
const SAMPLE_FILE_NAME: &str = "/sample.txt";

fn main() {
    let path = format!("{}{}", env!("CARGO_MANIFEST_DIR"), INPUT_FILE_NAME);
    dbg!(&path);
    let input = read_to_string(path).expect("failed to read input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 1 take two: {}", part1_take_two(&input));
    println!("Part 2: {}", part2(&input));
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

fn part1_take_two(input: &str) -> i64 {
    let mut results_map = HashMap::new();
    for line in input.lines() {
        let num: i64 = line.parse().unwrap();
        let count = results_map.entry(num).or_insert(0);
        *count += 1;
    }
    let mut top = [(0,0), (0,0), (0,0)];

    for (num, count) in results_map {
        if count > top[0].1 {
            top[0] = (num, count);
            top.sort_by_key(|k| k.1);
        }
    }
    top[0].0 * top[1].0 * top[2].0
}

fn part2(input: &str) -> i64 {
    let mut results_map = HashMap::new();
    for line in input.lines() {
        let num: i64 = line.parse().unwrap();
        let count = results_map.entry(num).or_insert(0);
        *count += 1;
    }
    let mut bottom = [(0,i32::MAX), (0,i32::MAX), (0,i32::MAX)];

    for (num, count) in results_map {
        if count < bottom[0].1 {
            bottom[0] = (num, count);
            bottom.sort_by_key(|k| k.1);
            bottom.reverse()
        }
    }
    bottom[0].0 * bottom[1].0 * bottom[2].0
}

#[cfg(test)]
mod tests {
    use std::fmt::format;
    use super::*;

    #[test]
    fn test_part1_sample() {
        let sample_path = format!("{}{}", env!("CARGO_MANIFEST_DIR"), SAMPLE_FILE_NAME);
        let input = read_to_string(sample_path).expect("Failed to read sample file");

        assert_eq!(part1(&input), 186276);
    }

    #[test]
    fn test_part2_sample() {
        let sample_path = format!("{}{}", env!("CARGO_MANIFEST_DIR"), SAMPLE_FILE_NAME);
        let input = read_to_string(sample_path).expect("failed to read sample file");

        assert_eq!(part2(&input), 193050);
    }
}
