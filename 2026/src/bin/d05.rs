use itertools::{Itertools, iproduct};
use std::collections::HashSet;
use std::time::Instant;
use std::{fs::File, io::Read};

use crate::Operator::Oct;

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

#[derive(Debug)]
enum Operator {
    A,
    MulA,
    DivA,
    ReplAB,
    Oct,
    Bksp,
    Noop,
}

#[derive(Debug)]
struct Instruction {
    operator: Operator,
    a: u32,
    b: u32,
}

impl Instruction {
    fn execute(&self, num: u32) -> u32 {
        match self.operator {
            Operator::A => num * 10 + self.a,
            Operator::MulA => num * self.a,
            Operator::DivA => num / self.a,
            Operator::ReplAB => num
                .to_string()
                .replace(&self.a.to_string(), &self.b.to_string())
                .parse::<u32>()
                .unwrap(),
            Operator::Oct => format!("{num:o}").parse::<u32>().unwrap(),
            Operator::Bksp => num / 10,
            Operator::Noop => num,
        }
    }
    fn from(input: String) -> Instruction {
        if input.len() == 1 {
            Instruction {
                operator: Operator::A,
                a: input.parse::<u32>().unwrap(),
                b: 0,
            }
        } else if input.starts_with("*") {
            Instruction {
                operator: Operator::MulA,
                a: input.chars().next_back().unwrap().to_digit(10).unwrap(),
                b: 0,
            }
        } else if input.starts_with("/") {
            Instruction {
                operator: Operator::DivA,
                a: input.chars().next_back().unwrap().to_digit(10).unwrap(),
                b: 0,
            }
        } else if input.contains("->") {
            Instruction {
                operator: Operator::ReplAB,
                a: input.chars().next().unwrap().to_digit(10).unwrap(),
                b: input.chars().next_back().unwrap().to_digit(10).unwrap(),
            }
        } else if input == "oct" {
            Instruction {
                operator: Oct,
                a: 0,
                b: 0,
            }
        } else if input == "bksp" {
            Instruction {
                operator: Operator::Bksp,
                a: 0,
                b: 0,
            }
        } else {
            unreachable!()
        }
    }
}

pub fn p1(input: &str) -> u32 {
    let mut instructions = input
        .split_whitespace()
        .map(|i| {
            // strip the []
            let mut chars = i.chars();
            chars.next();
            chars.next_back();
            Instruction::from(chars.collect::<String>())
        })
        .collect_vec();
    instructions.push(Instruction {
        operator: Operator::Noop,
        a: 0,
        b: 0,
    });

    let triples = iproduct!(&instructions, &instructions, &instructions);

    triples
        .map(|t| [t.0, t.1, t.2].iter().fold(0, |acc, e| e.execute(acc)))
        .unique()
        .sum()
}

pub fn p2(input: &str) -> u32 {
    let instructions = input
        .split_whitespace()
        .map(|i| {
            // strip the []
            let mut chars = i.chars();
            chars.next();
            chars.next_back();
            Instruction::from(chars.collect::<String>())
        })
        .collect_vec();

    fn p2helper(instructions: &[Instruction], set: &mut HashSet<u32>, current: u32) {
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
