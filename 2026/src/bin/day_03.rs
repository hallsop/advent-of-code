use std::cmp::min;
use std::fs;



fn cell(grid: &[Vec<char>], row: isize, col: isize) -> Option<char> {
    let r = usize::try_from(row).ok()?;
    let c = usize::try_from(col).ok()?;
    grid.get(r)?.get(c).copied()
}

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day_03/input");
    let contents = fs::read_to_string(path).expect("error");

    let grid: Vec<Vec<char>> = contents.lines().map(|line| line.chars().collect()).collect();
    let max_y = grid.len();
    let max_x = grid[0].len();
    let max_size = min(max_y, max_x) as isize;
    let mut count: u32 = 0;
    let mut count_2: u32 = 0;
        for j in 0..max_size {
            for k in 0..max_size {
                for a in -(max_size - 1)..=(max_size - 1) {
                    for b in -(max_size - 1)..=(max_size - 1) {
                        if a == 0 && b == 0 {
                            continue;
                        }

                        let corner1 = (j, k);
                        let corner2 = (j + a, k + b);
                        let corner3 = (j + a - b, k + b + a);
                        let corner4 = (j - b, k + a);

                        let mut not_sq = false;
                        for coord in vec![corner1, corner2, corner3, corner4] {
                            if cell(&grid, coord.0, coord.1) != Some('#') {
                                not_sq = true;
                            }
                        }
                        if !not_sq {
                            if a == 0 || b == 0 {
                                count += 1;
                            }
                            count_2 += 1;
                        }
                    }
                }
            }
        }

    println!("Part 1: {}", count/4);
    println!("Part 2: {}", count_2/4);

}