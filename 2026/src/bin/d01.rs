use itertools::Itertools;
use std::collections::HashMap;
use std::time::Instant;
use std::{fs::File, io::Read};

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
    let mut occurences = HashMap::new();
    for num in input.lines() {
        occurences
            .entry(num.trim())
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    occurences
        .iter()
        .sorted_by(|a, b| b.1.cmp(a.1))
        .take(3)
        .map(|(k, _)| k.parse::<u32>().unwrap())
        .product()
}

pub fn p2(input: &str) -> u32 {
    let mut occurences = HashMap::new();
    for num in input.lines() {
        occurences
            .entry(num.trim())
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    occurences
        .iter()
        .sorted_by(|a, b| a.1.cmp(b.1))
        .take(3)
        .map(|(k, _)| k.parse::<u32>().unwrap())
        .product()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        let expected = 186276;
        let example = r"57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
";
        assert_eq!(p1(example), expected);
    }

    #[test]
    fn test_part2() {
        let expected = 193050;
        let example = r"57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
";
        assert_eq!(p2(example), expected);
    }
}
