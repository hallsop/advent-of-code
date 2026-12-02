use std::collections::HashMap;
use std::fs;

const ORDER: &str = "roygbv";

fn find_next(i: i32, dest: char) -> (i32, i32){
    let dest_i = ORDER.chars().position(|c| c == dest).unwrap() as i32;
    let dist: i32;
    if dest_i == i {
        dist = ORDER.len() as i32;
    }
    else {
        dist = (dest_i - i).rem_euclid(ORDER.len() as i32);
    }
    (dist, dest_i)
}

fn find_next_best(i: i32, counts: &mut HashMap<char, i32>) -> (i32, i32) {
    let mut dists: HashMap<char, i32> = HashMap::new();
    for (c, n) in counts.iter() {
        if *n == 0 {
            continue;
        }
        let dist: i32;
        (dist, _)  = find_next(i, *c);
        if dists.get(c).copied().unwrap_or(0) < dist {
            dists.insert(*c, dist);
        }
    }
    let longest = dists.iter().max_by_key(|(_, dist)| *dist).unwrap();
    *counts.get_mut(longest.0).unwrap() -= 1;
    (*longest.1, ORDER.chars().position(|c| c == *longest.0).unwrap() as i32)
}


fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day_02/input");
    let contents = fs::read_to_string(path).expect("error").replace('\n', "");

    let mut i = 0;
    let mut total_distance = 0;
    for c in contents.chars() {
        let dist: i32;
        (dist, i)  = find_next(i, c);
        total_distance += dist;
    }
    println!("Part 1: {}", total_distance);

    total_distance = 0;
    i = 0;
    let mut counts: HashMap<char, i32> = HashMap::new();
    for c in contents.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }
    for _ in 0..contents.len() {
        let dist: i32;
        (dist, i) = find_next_best(i, & mut counts);
        total_distance += dist;
    }
    println!("Part 2: {}", total_distance);
}