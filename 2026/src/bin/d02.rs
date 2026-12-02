use std::collections::HashMap;
use std::ops::Rem;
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

pub fn p1(input: &str) -> u32 {
    input
        .trim()
        .chars()
        .fold((0, 'r'), |(score, current), char| {
            (
                if char == current {
                    6
                } else {
                    ("roygbv".chars().position(|v| v == char).unwrap() as i32
                        - "roygbv".chars().position(|v| v == current).unwrap() as i32)
                        .rem_euclid(6)
                } + score,
                char,
            )
        })
        .0 as u32
}

pub fn p2(input: &str) -> u32 {
    input
        .trim()
        .chars()
        .unique()
        .sorted_by_key(|c| "oygbvr".chars().position(|v| v == *c).unwrap())
        .rev()
        .fold((0, 'r'), |(score, current), char| {
            (
                if char == current {
                    6
                } else {
                    ("roygbv".chars().position(|v| v == char).unwrap() as i32
                        - "roygbv".chars().position(|v| v == current).unwrap() as i32)
                        .rem_euclid(6)
                } + score,
                char,
            )
        })
        .0 as u32
        + input
            .trim()
            .chars()
            .counts()
            .values()
            .map(|v| ((v - 1) * 6) as u32)
            .sum::<u32>()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(p1("roygbv"), 11);
        assert_eq!(p1("vbgyor"), 30);
        assert_eq!(p1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(p2("rybryb"), 32);
        assert_eq!(p2("vrvbvg"), 33);
        assert_eq!(p2("groovyyoyo"), 55);
        assert_eq!(p2("roygbvroygbvroygbv"), 103);
    }
}
