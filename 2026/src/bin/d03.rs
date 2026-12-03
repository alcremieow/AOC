use std::time::Instant;
use std::{fs::File, io::Read};

use itertools::Itertools;

fn main() {
    // get day number from file
    let day = file!().split('/').next_back().unwrap()[1..3].to_owned();

    // read input
    let path = format!("input/input{day}.txt");
    println!("{}", path);
    let mut file = File::open(path).expect("File not found");
    let mut input = String::new();
    file.read_to_string(&mut input).expect("cannot read file");

    // measure time needed to run both parts
    let mut now: Instant;
    let mut elapsed: std::time::Duration;

    now = Instant::now();
    let p1result = p1(&input);
    elapsed = now.elapsed();

    println!("Part 1 solution in: {:.2?}", elapsed);
    println!("{}", p1result);

    now = Instant::now();
    let p2result = p2(&input);
    elapsed = now.elapsed();

    println!("Part 2 solution in: {:.2?}", elapsed);
    println!("{}", p2result);
}

pub fn print_grid(grid: &[Vec<char>], highlights: &[(usize, usize)]) {
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            let c = if highlights.contains(&(y, x)) {
                '0'
            } else {
                grid[y][x]
            };
            print!("{c}");
        }
        println!();
    }
    println!();
}

pub fn p1(input: &str) -> u32 {
    let grid: Vec<Vec<char>> = input
        .trim()
        .lines()
        .map(|l| l.trim().chars().collect())
        .collect_vec();
    let mut squares = 0;
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            if grid[y][x] != '#' {
                continue;
            }

            for n in 1..(grid.len() - y).min(grid[y].len() - x) {
                let dx = x + n;
                let dy = y + n;
                if [(y, x), (dy, x), (y, dx), (dy, dx)]
                    .iter()
                    .all(|(y_, x_)| grid[*y_][*x_] == '#')
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

pub fn p2(input: &str) -> u32 {
    let grid: Vec<Vec<char>> = input
        .trim()
        .lines()
        .map(|l| l.trim().chars().collect())
        .collect_vec();
    let mut squares = 0;
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            if grid[y][x] != '#' {
                continue;
            }

            for dy in 0..(grid.len() - y) as isize {
                for dx in 1..(grid[y].len() - x) as isize {
                    if [
                        (y as isize, x as isize),
                        (y as isize + dy, x as isize + dx),
                        (y as isize + dy + dx, x as isize + dx - dy),
                        (y as isize + dx, x as isize - dy),
                    ]
                    .iter()
                    .all(|(y_, x_)| {
                        (*y_ as usize) < grid.len()
                            && (*x_ as usize) < grid[y].len()
                            && grid[*y_ as usize][*x_ as usize] == '#'
                    }) {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        let example = r"#.###
        .##.#
        ##.##
        .#.#.
        .##.#";
        assert_eq!(p1(example), 1);
        let example = r"#...#
        .....
        ..#.#
        .....
        #.#.#";
        assert_eq!(p1(example), 2);
        let example = r"#####
        #####
        #####
        #####
        #####";
        assert_eq!(p1(example), 30);
    }

    #[test]
    fn test_part2() {
        let example = r"#..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#";
        assert_eq!(p2(example), 6);

        let example = r"..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..";
        assert_eq!(p2(example), 6);

        let example = r"#.###
        .##.#
        ##.##
        .#.#.
        .##.#";
        assert_eq!(p2(example), 5);

        let example = r"#######
        #######
        #######
        #######
        #######
        #######
        #######";
        assert_eq!(p2(example), 196);
    }
}
