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
        .lines()
        .map(|l| l.trim().chars().collect_vec())
        .map(|code| {
            // count up
            (1..=code.len())
                .filter_map(|i| {
                    // split barcode into chunks of size i and compare previous chunk result with the next
                    // first "previous" chunk result only consists of ?
                    code.chunks(i).try_fold((i, "?".repeat(i)), |acc, e| {
                        let fst = acc.1;
                        let mut snd = e.iter().collect::<String>();
                        
                        // pad last chunk with ? to match length
                        while fst.len() != snd.len() {
                            snd.push('?');
                        }

                        // compare chunks by replacing ? with letter if present and failing if two different letters are present in the same spot
                        fst.chars()
                            .zip(snd.chars())
                            .map(|(a, b)| {
                                if a == '?' && b == '?' {
                                    Some('?')
                                } else if a == '?' || a == b {
                                    Some(b)
                                } else if b == '?' {
                                    Some(a)
                                } else {
                                    // fail
                                    None
                                }
                            })
                            // return String (new chunk) or None if present
                            .collect::<Option<String>>()
                            // return (i, new chunk) or None
                            .map(|new| (acc.0, new))
                    })
                })
                // None's get ignored by filter_map so the first value has to be the minimum working length
                .next()
                .expect("there has to be a solution for each barcode")
                .0
        })
        .sum::<usize>() as u32
}

pub fn p2(input: &str) -> u32 {
    p1(&input.lines().map(|l| l.trim()).join(""))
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
        let expected = 16;
        let example = r"rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r";
        assert_eq!(p2(example), expected);
    }
}
