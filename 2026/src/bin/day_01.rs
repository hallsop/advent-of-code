use std::collections::HashMap;
use std::fs;

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day_01/input");
    let contents = fs::read_to_string(path).expect("error");

    let mut counts: HashMap<i32, i32> = HashMap::new();

    for line in contents.lines() {
        let number: i32 = line.trim().parse().expect("not a number");
        *counts.entry(number).or_insert(0) += 1;
    };

    let mut top_3: Vec<i32> = Vec::new();
    let mut bottom_3: Vec<i32> = Vec::new();
    for _ in 0..3 {
        let max_pair = counts.iter().max_by_key(|(_num, count)| *count).unwrap();
        let min_pair = counts.iter().min_by_key(|(num, count)| *count).unwrap();
        let max = *max_pair.0;
        let min = *min_pair.0;
        counts.remove(&max);
        counts.remove(&min);
        top_3.push(max);
        bottom_3.push(min);
    }

    let part_1: i32 = top_3.iter().product();
    let part_2: i32 = bottom_3.iter().product();
    println!("Part 1: {}", part_1);
    println!("Part 2: {}", part_2);
}
