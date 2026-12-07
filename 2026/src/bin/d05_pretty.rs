use itertools::{Itertools, iproduct};
use std::collections::HashSet;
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

#[derive(Debug, Clone)]
enum Operator {
    A(u32),
    MulA(u32),
    DivA(u32),
    ReplAB { a: u32, b: u32 },
    Oct,
    Bksp,
    Noop,
}

impl Operator {
    fn execute(&self, num: u32) -> u32 {
        match self {
            Operator::A(a) => num * 10 + a,
            Operator::MulA(a) => num * a,
            Operator::DivA(a) => num / a,
            Operator::ReplAB { a, b } => num
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse::<u32>()
                .unwrap(),
            Operator::Oct => format!("{num:o}").parse::<u32>().unwrap(),
            Operator::Bksp => num / 10,
            Operator::Noop => num,
        }
    }
    fn from(input: &str) -> Operator {
        if input.len() == 1 {
            Operator::A(input.parse().unwrap())
        } else if let Some(input) = input.strip_prefix("*") {
            Operator::MulA(input.parse().unwrap())
        } else if let Some(input) = input.strip_prefix("/") {
            Operator::DivA(input.parse().unwrap())
        } else if let Some((a, b)) = input.split_once("->") {
            Operator::ReplAB {
                a: a.parse().unwrap(),
                b: b.parse().unwrap(),
            }
        } else if input == "oct" {
            Operator::Oct
        } else if input == "bksp" {
            Operator::Bksp
        } else {
            unreachable!()
        }
    }
}

pub fn p1(input: &str) -> u32 {
    let instructions = input
        .split_whitespace()
        .map(|i| {
            // strip the []
            Operator::from(&i[1..(i.len() - 1)])
        })
        .chain([Operator::Noop])
        .collect_vec();

    iproduct!(&instructions, &instructions, &instructions)
        .map(|(a, b, c)| [a, b, c].iter().fold(0, |acc, e| e.execute(acc)))
        .unique()
        .sum()
}

pub fn p2(input: &str) -> u32 {
    let instructions = input
        .split_whitespace()
        .map(|i| {
            // strip the []
            Operator::from(&i[1..(i.len() - 1)])
        })
        .collect_vec();

    fn p2helper(instructions: &[Operator], set: &mut HashSet<u32>, current: u32) {
        set.insert(current);

        for i in instructions {
            let new = i.execute(current);
            // only continue if new num does not have more than 4 digits or has already been reached as that would just result in a loop
            if new.to_string().len() <= 4 && !set.contains(&new) {
                p2helper(instructions, set, new);
            }
        }
    }

    let mut set = HashSet::new();
    p2helper(&instructions, &mut set, 0);

    set.iter().sum()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        let expected = 4268;
        let example = r"[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(p1(example), expected);
    }

    #[test]
    fn test_part2() {
        let expected = 35332647;
        let example = r"[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(p2(example), expected);
    }
}