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
const COLORS: &str = "roygbv";

fn matches_barcode(barcode: &[char], test: &str) -> bool {
    if test.is_empty() || test.len() > barcode.len() {
        return false;
    }
    let res = test
        .chars()
        .cycle()
        .zip(barcode.iter())
        .all(|(t, b)| *b == '?' || t == *b);
    // println!("{}, {}, {}", barcode.iter().collect::<String>(), test, res);
    res
}

fn rec(barcode: &Vec<char>, current: &mut String, smallest: &mut String) -> bool {
    if matches_barcode(barcode, current) {
        if smallest.is_empty() || current.len() < smallest.len() {
            *smallest = current.clone();
        }
        return true;
    }
    if current.len() >= barcode.len() {
        return false;
    }
    if let c = barcode[current.len()]
        && c != '?'
    {
        (*current).push(c);
        return rec(barcode, current, smallest);
    } else {
        for c in COLORS.chars() {
            let before = current.clone();
            (*current).push(c);
            rec(barcode, current, smallest);
            *current = before.clone();
        }
    }

    return false;
}

pub fn p1(input: &str) -> u32 {
    input
        .lines()
        .map(|l| l.trim().chars().collect_vec())
        .map(|code| {
            let mut smallest = String::from("");
            rec(&code, &mut String::from(""), &mut smallest);
            // println!(
            //     "{} {} {}\n------------",
            //     code.iter().collect::<String>(),
            //     smallest,
            //     smallest.len()
            // );
            smallest.len() as u32
        })
        .sum()
}

pub fn p2(input: &str) -> u32 {
    return 0;
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        let expected = 16;
        let example = r"rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???
        royg";
        assert_eq!(p1(example), expected + 4);
    }

    #[test]
    fn test_part2() {
        let expected = 0;
        let example = r"";
        assert_eq!(p2(example), expected);
    }
}
