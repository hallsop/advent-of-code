use std::fs;

fn is_equal(a: &[char], b: &[char]) -> bool {
    if a == b {
        return true;
    }
    if a.len() < b.len() {

    }
    for i in 0..a.len() {
        let _a = a.get(i).copied().unwrap_or('?');
        let _b = b.get(i).copied().unwrap_or('?');
        if _a != _b {
            if _a != '?' && _b != '?' {
                return false;
            }
        }
    }
    true
}


fn check_sequence(barcode: &Vec<char>, i: usize) -> bool{
    let chunks = barcode.chunks(i);
    for chunk_a in chunks.clone() {
        for chunk_b in chunks.clone() {
            if !is_equal(chunk_a, chunk_b) {
                return false;
            }
        }
    }
    true
}

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day_04/input");
    let contents = fs::read_to_string(path).expect("error");


    let mut count = 0;
    for line in contents.lines() {
        let barcode: Vec<char> = line.chars().collect();
        // find shortest repeating sequence
        let mut shortest: usize = 0;
        for i in 1..=barcode.len() {
            if check_sequence(&barcode, i) {
                shortest = i;
                break;
            }
        }
        count += shortest;
    }
    println!("Part 1: {}", count);

    let contents_2 = fs::read_to_string(path).expect("error").replace('\n', "");
    let mut shortest_2 = 0;
    let barcode_2: Vec<char> = contents_2.chars().collect();
    for i in 1..=barcode_2.len() {
        if check_sequence(&barcode_2, i) {
            shortest_2 = i;
            break;
        }
    }
    println!("Part 2: {}", shortest_2);


}