use std::collections::{HashMap, HashSet, VecDeque};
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
    let mut full_mapping: HashMap<&str, HashSet<&str>> = HashMap::new();

    input
        .lines()
        .map(|l| l.trim().split_once("-").unwrap())
        .map(|(num, nums)| (num, nums.split(',').collect::<Vec<&str>>()))
        .for_each(|(num, nums)| {
            nums.iter().for_each(|n| {
                full_mapping
                    .entry(n)
                    .and_modify(|f| {
                        f.insert(num);
                    })
                    .or_insert(HashSet::from([num]));
            });

            full_mapping
                .entry(num)
                .and_modify(|f| f.extend(nums.clone()))
                .or_insert(nums.into_iter().collect::<HashSet<&str>>());
        });

    let mut dist_to_corner = HashMap::<&str, usize>::new();

    let corners = full_mapping
        .iter()
        .filter(|(_, nums)| nums.len() == 2)
        .collect_vec();

    let mut queue: VecDeque<(&str, usize)> = corners.iter().map(|(c, _)| (**c, 0)).collect();
    let mut computed = HashSet::new();
    corners.iter().for_each(|(k, _)| {
        computed.insert(*k);
    });

    while !queue.is_empty() {
        let (num, dist) = queue.pop_front().unwrap();
        dist_to_corner.insert(num, dist);

        for new_num in full_mapping.get(num).unwrap() {
            if !dist_to_corner.contains_key(new_num) && !computed.contains(new_num) {
                queue.push_back((new_num, dist + 1));
                computed.insert(new_num);
            }
        }
    }
    dist_to_corner
        .iter()
        .max_by_key(|f| f.1)
        .unwrap()
        .0
        .parse()
        .unwrap()
}

pub fn p2(input: &str) -> u32 {
    let mut full_mapping: HashMap<&str, HashSet<&str>> = HashMap::new();

    input
        .lines()
        .map(|l| l.trim().split_once("-").unwrap())
        .map(|(num, nums)| (num, nums.split(',').collect::<Vec<&str>>()))
        .for_each(|(num, nums)| {
            nums.iter().for_each(|n| {
                full_mapping
                    .entry(n)
                    .and_modify(|f| {
                        f.insert(num);
                    })
                    .or_insert(HashSet::from([num]));
            });

            full_mapping
                .entry(num)
                .and_modify(|f| f.extend(nums.clone()))
                .or_insert(nums.into_iter().collect::<HashSet<&str>>());
        });

    fn get_dist_to(full_mapping: &HashMap<&str, HashSet<&str>>, from: &str, to: &str) -> usize {
        let mut queue = VecDeque::from([(from, 0)]);
        let mut computed = HashSet::from([from]);

        while !queue.is_empty() {
            let (num, dist) = queue.pop_front().unwrap();

            for new_num in full_mapping.get(num).unwrap() {
                if *new_num == to {
                    return dist + 1;
                }

                if !computed.contains(new_num) {
                    queue.push_back((new_num, dist + 1));
                    computed.insert(new_num);
                }
            }
        }
        unreachable!();
    }

    let dist_1_2026 = get_dist_to(&full_mapping, "1", "2026");
    let dist_2_2026 = get_dist_to(&full_mapping, "2", "2026");
    let dist_3_2026 = get_dist_to(&full_mapping, "3", "2026");

    println!("{dist_1_2026} {dist_2_2026} {dist_3_2026}");
    for x in 0..=full_mapping.len(){
        for y in 0..=full_mapping.len(){
            if x.abs_diff(47) + y.abs_diff(30) != dist_1_2026{
                continue;
            }
            if x.abs_diff(29) + y.abs_diff(59) != dist_2_2026{
                continue;
            }
            if x.abs_diff(56) + y.abs_diff(35) != dist_3_2026{
                continue;
            }
            println!("awawawa {x},{y}")
        }
    }
    0
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        let expected = 6;
        let example = r"7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3";
        assert_eq!(p1(example), expected);
    }

    #[test]
    fn test_part2() {
        let expected = 0;
        let example = r"";
        assert_eq!(p2(example), expected);
    }
}
