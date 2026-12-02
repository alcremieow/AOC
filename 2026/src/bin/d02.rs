use std::collections::HashMap;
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
    // get a hashmap of the distance from every char to every char
    let distances = "roygbv"
        .repeat(2)
        .chars()
        .enumerate()
        .combinations(2)
        .map(|v| (v[1].0 - v[0].0, (v[0].1, v[1].1)))
        .fold(
            HashMap::<(char, char), usize>::new(),
            |mut hmap, (d, (c1, c2))| {
                hmap.entry((c1, c2))
                    .and_modify(|e| *e = (*e).min(d))
                    .or_insert(d);
                hmap
            },
        );

    // walk from char to char while summing up the distances walked
    input
        .trim()
        .chars()
        .fold((0, 'r'), |(score, current), char| {
            (score + distances.get(&(current, char)).unwrap(), char)
        })
        .0 as u32
}

pub fn p2(input: &str) -> u32 {
    // get a hashmap of the distance from every char to every char
    let distances = "roygbv"
        .repeat(2)
        .chars()
        .enumerate()
        .combinations(2)
        .map(|v| (v[1].0 - v[0].0, (v[0].1, v[1].1)))
        .fold(
            HashMap::<(char, char), usize>::new(),
            |mut hmap, (d, (c1, c2))| {
                hmap.insert((c1, c2), d);
                hmap
            },
        );

    // calculate the score ignoring the character changes, e.g. for royyybb calculate scores for y->y->y,b->b
    let mut unique = input.trim().chars().counts();
    let score: usize = unique.values().map(|v| (v - 1) * 6).sum();

    // calculate the order for the changes, so for royyybb determine order of royb, which is rbyo
    let mut order = vec!['r'];
    let mut current = 'r';
    while unique.len() > 1 {
        unique.remove(&current);
        current = *unique
            .iter()
            .map(|v| (v, distances.get(&(current, *v.0)).unwrap()))
            .max_by_key(|v| v.1)
            .unwrap()
            .0
            .0;
        order.push(current);
    }

    // calculate the score of changes and add that to the score of non-changes
    (order
        .iter()
        .fold((0, 'r'), |(score, current), char| {
            (
                score + distances.get(&(current, *char)).unwrap_or(&0),
                *char,
            )
        })
        .0
        + score) as u32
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
