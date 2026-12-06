use std::collections::{HashMap, VecDeque};
use std::fs;

fn bfs_dist(nodes: &HashMap<usize, Vec<usize>>, start: usize) -> HashMap<usize, usize> {
    let mut queue: VecDeque<usize> = VecDeque::new();
    let mut visited: Vec<usize> = Vec::new();
    let mut distances: HashMap<usize, usize> = HashMap::new();
    visited.push(start);
    queue.push_back(start);
    distances.insert(start, 0);
    while !queue.is_empty() {
        let current = queue.pop_front().unwrap();
        for next in &nodes[&current] {
            if !visited.contains(next) {
                visited.push(*next);
                queue.push_back(*next);
                distances.insert(*next, distances.get(&current).unwrap() + 1);
            }
        }
    }
    distances
}

fn get_pos(dists_map_1: &HashMap<usize, usize>, dists_map_2: &HashMap<usize, usize>, id: usize, n: isize) -> (isize, isize) {
    let a = dists_map_1[&id] as isize;
    let b = dists_map_2[&id] as isize;
    let x = (a + b - (n - 1)) / 2;
    let y = (a - b + (n - 1)) / 2;
    (x, y)
}

fn sub(a: (isize, isize), b: (isize, isize)) -> (isize, isize) {
    (a.0 - b.0, a.1 - b.1)
}

fn find_transform(
    d2_grid: (isize, isize),
    d3_grid: (isize, isize),
    d2_puzzle: (isize, isize),
    d3_puzzle: (isize, isize),
) -> Option<(bool, isize, isize)> {
    for swap in [false, true] {
        for first_sign in [1isize, -1] {
            for second_sign in [1isize, -1] {
                let t = |(r, c): (isize, isize)| {
                    let (a, b) = if swap { (c, r) } else { (r, c) };
                    (first_sign * a, second_sign * b)
                };
                if t(d2_grid) == d2_puzzle && t(d3_grid) == d3_puzzle {
                    return Some((swap, first_sign, second_sign));
                }
            }
        }
    }
    None
}

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day_06/input");
    let contents = fs::read_to_string(path).expect("error");
    let mut lights: HashMap<usize, Vec<usize>> = HashMap::new();
    for line in contents.lines() {
        let id = line.split('-').nth(0).unwrap().parse::<usize>().unwrap();
        for light in line.split('-').nth(1).unwrap().split(',').map(|x| x.parse::<usize>().unwrap()) {
            lights.entry(light).or_insert_with(Vec::new).push(id);
            lights.entry(id).or_insert_with(Vec::new).push(light);
        }
    }
    let total_lights = lights.len();
    let n = total_lights.isqrt();
    let corners: Vec<_> = lights.clone().into_iter().filter(|l| l.1.len() == 2).collect();
    let mut potential_centers: HashMap<usize, usize> = HashMap::new();


    let mut dists_maps: Vec<HashMap<usize, usize>> = Vec::new();


    for corner in corners.clone() {
        let dists = bfs_dist(&lights, corner.0);
        dists_maps.push(dists.clone());
        let middles = dists.iter().filter(|d| *d.1 == n - 1);
        for middle in middles {
            *potential_centers.entry(*middle.0).or_insert(0) += 1;
        }
    }

    // hacky guess but basically going to work
    println!("Part 1: {:?}", potential_centers.iter().max_by_key(|(_, v)| *v).unwrap().0);

    let coordinates: HashMap<usize, (isize, isize)> = HashMap::from([
        (1, (47, 30)),
        (2, (29, 59)),
        (3, (56, 35)),
    ]);



    let first_corner = corners[0].0;
    // find an adjacent corner i.e. one with n-1 distance away
    let mut adjacent_corner_map_idx: Option<usize> = None;
    for i in 1..dists_maps.len() {
        if dists_maps[i].get(&first_corner).is_some_and(|&d| d == n - 1) {
            adjacent_corner_map_idx = Some(i);
            break;
        }
    }
    assert!(adjacent_corner_map_idx.is_some());


    let dist_1 = dists_maps[0].clone();
    let dist_2 = dists_maps[adjacent_corner_map_idx.unwrap()].clone();

    let mut raw_coords: HashMap<usize, (isize, isize)> = HashMap::new();
    for i in coordinates.keys() {
        let (x, y) = get_pos(&dist_1, &dist_2, *i, n as isize);
        raw_coords.insert(*i, (x, y));
    }

    let (x, y) = get_pos(&dist_1, &dist_2, corners[0].0, n as isize);
    raw_coords.insert(corners[0].0, (x, y));

    let id: usize = 2026;
    let (x, y) = get_pos(&dist_1, &dist_2, id, n as isize);
    raw_coords.insert(id, (x, y));


    let grid_id_to_1 = sub(raw_coords[&id], raw_coords[&1]);

    let (swap_axes, first_sign, second_sign) = find_transform(
        sub(raw_coords[&2], raw_coords[&1]),
        sub(raw_coords[&3], raw_coords[&1]),
        sub(coordinates[&2], coordinates[&1]),
        sub(coordinates[&3], coordinates[&1]),
    ).expect("err");

    let (a, b) = if swap_axes {
        (grid_id_to_1.1, grid_id_to_1.0)
    } else {
        (grid_id_to_1.0, grid_id_to_1.1)
    };
    let x = coordinates[&1].0 + first_sign * a;
    let y = coordinates[&1].1 + second_sign * b;

    println!("Part 2: {:?},{:?}", x, y);
}

