use std::collections::HashMap;
use std::str;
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
    println!("{},{}", p1result.0, p1result.1);

    now = Instant::now();
    let p2result = p2_non_working(&input);
    elapsed = now.elapsed();

    println!("Part 2 solution in: {:.2?}", elapsed);
    println!("{},{}", p2result.0, p2result.1);
}

fn convert(tuple: &str) -> (i32, i32) {
    tuple
        .trim()
        .split_once(",")
        .map(|(v1, v2)| (v1.parse::<i32>().unwrap(), v2.parse::<i32>().unwrap()))
        .unwrap()
}

pub fn p1(input: &str) -> (i32, i32) {
    let mapping = input
        .lines()
        .map(|l| l.trim().split_once(" ").unwrap())
        .collect::<HashMap<&str, &str>>();

    fn rec(key: &str, mapping: &HashMap<&str, &str>) -> (i32, i32) {
        let instruction = mapping.get(key).unwrap().replace("is ", "");

        if instruction.contains("at") {
            convert(instruction.replace("at", "").as_str())
        } else if instruction.contains("from") {
            let (pos, other) = instruction.split_once(" from ").unwrap();
            let pos = convert(pos);
            let other = rec(other, mapping);
            (pos.0 + other.0, pos.1 + other.1)
        } else if instruction.contains("between") {
            let instruction = instruction.replace("between ", "");
            let (a, b) = instruction.split_once(" and ").unwrap();
            let a = rec(a, mapping);
            let b = rec(b, mapping);
            ((a.0 + b.0) / 2, (a.1 + b.1) / 2)
        } else {
            unreachable!()
        }
    }

    rec("SHOVEL", &mapping)
}

#[derive(Clone, Debug)]
enum Relation {
    Offset(String, (i32, i32)),
    Between(String, String),
    // reversed between, meaning c between a and b means a = b + ((c - b) * 2)
    Opposite { edge: String, middle: String },
}
impl Relation {
    pub fn execute(&self, positions: &HashMap<String, (i32, i32)>) -> (i32, i32) {
        match &self {
            Self::Offset(other, pos) => {
                let p = positions.get(other.as_str()).unwrap();
                (p.0 + pos.0, p.1 + pos.1)
            }
            Self::Between(a, b) => {
                let a = positions.get(a.as_str()).unwrap();
                let b = positions.get(b.as_str()).unwrap();
                ((a.0 + b.0) / 2, (a.1 + b.1) / 2)
            }
            Self::Opposite { edge, middle } => {
                let edge = positions.get(edge.as_str()).unwrap();
                let middle = positions.get(middle.as_str()).unwrap();
                let diff = ((middle.0 - edge.0) * 2, (middle.1 - edge.1) * 2);
                (edge.0 + diff.0, edge.1 + diff.1)
            }
        }
    }
}

#[derive(Clone, Debug)]
struct Instruction {
    depends_on: Vec<String>,
    relation: Relation,
}

// unfortunately not working, will need to solve linear equations for this
pub fn p2_non_working(input: &str) -> (i32, i32) {
    
    let mapping = input.lines().map(|l| l.trim().split_once(" ").unwrap());

    fn add_or_insert(map: &mut HashMap<String, Vec<Instruction>>, k: &str, i: Instruction) {
        map.entry(k.to_string())
            .and_modify(|m| m.push(i.clone()))
            .or_insert(vec![i]);
    }

    let mut remaining_instructions: HashMap<String, Vec<Instruction>> = HashMap::new();
    for (k, i) in mapping.clone() {
        let instruction = i.replace("is ", "");
        if instruction.contains("from") {
            let (pos, other) = instruction.split_once(" from ").unwrap();
            let pos = convert(pos);
            add_or_insert(
                &mut remaining_instructions,
                k,
                Instruction {
                    depends_on: vec![other.to_string()],
                    relation: Relation::Offset(other.to_string(), pos),
                },
            );
            add_or_insert(
                &mut remaining_instructions,
                other,
                Instruction {
                    depends_on: vec![k.to_string()],
                    relation: Relation::Offset(k.to_string(), (-pos.0, -pos.1)),
                },
            );
        } else if instruction.contains("between") {
            let instruction = instruction.replace("between ", "");
            let (a, b) = instruction.split_once(" and ").unwrap();
            add_or_insert(
                &mut remaining_instructions,
                k,
                Instruction {
                    depends_on: vec![a.to_string(), b.to_string()],
                    relation: Relation::Between(a.to_string(), b.to_string()),
                },
            );
            add_or_insert(
                &mut remaining_instructions,
                a,
                Instruction {
                    depends_on: vec![k.to_string(), b.to_string()],
                    relation: Relation::Opposite {
                        edge: b.to_string(),
                        middle: k.to_string(),
                    },
                },
            );
            add_or_insert(
                &mut remaining_instructions,
                b,
                Instruction {
                    depends_on: vec![k.to_string(), a.to_string()],
                    relation: Relation::Opposite {
                        edge: a.to_string(),
                        middle: k.to_string(),
                    },
                },
            );
        }
    }

    let mut positions: HashMap<String, (i32, i32)> = mapping
        .filter_map(|(key, instruction)| {
            if instruction.contains("at") {
                remaining_instructions.remove(key);
                return Some((
                    key.to_string(),
                    convert(instruction.replace("is at", "").trim()),
                ));
            }
            None
        })
        .collect::<HashMap<String, (i32, i32)>>();


    dbg!(&remaining_instructions);
    
    while !remaining_instructions.is_empty() {
        remaining_instructions.retain(|k, instructions| {
            for i in instructions {
                if i.depends_on.iter().all(|k| positions.contains_key(k)) {
                    positions.insert(k.clone(), i.relation.execute(&positions));
                    return false;
                }
            }
            true
        });
    }
    
    (0,0)

}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        let example = r"A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B";
        assert_eq!(p1(example), (10185, 13797));
    }
}
