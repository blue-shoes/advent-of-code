use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

use aoc_util::get_text_rows;

fn main() {
    let contents = get_text_rows(true);

    let before = Instant::now();
    let v = part_1(&contents);
    println!("Part 1 total instrutions: {v}");
    println!("Part 1 total time: {:?}", before.elapsed());

    let before = Instant::now();
    let one_line = contents.join("");
    let v = part_2(&one_line);
    println!("Part 2 total instructions: {v}");
    println!("Part 2 total time: {:?}", before.elapsed());
}

fn part_1(contents: &Vec<String>) -> usize {
    let mut count = 0;
    for ser in contents {
        count += part_2(ser);
    }
    count
}

fn part_2(line: &String) -> usize {
    let mut c_map = HashMap::new();
    for c in "roygbv".chars() {
        let idxs = line
            .chars()
            .enumerate()
            .filter(|(_, f)| *f == c)
            .map(|(idx, _)| idx)
            .collect::<Vec<_>>();
        c_map.insert(c, idxs);
    }

    'outer: for i in 1..line.len() {
        let mut mods = HashMap::new();
        for c in "roygbv".chars() {
            mods.insert(
                c,
                c_map[&c].iter().map(|v| v % i).collect::<HashSet<usize>>(),
            );
        }
        for (idx, c) in "roygb".chars().enumerate() {
            for c2 in "oygbv"[idx..].chars() {
                let intersection = mods.get(&c).unwrap().intersection(&mods.get(&c2).unwrap());
                if intersection.count() > 0 {
                    continue 'outer;
                }
            }
        }
        return i;
    }

    line.len()
}

#[cfg(test)]
mod test {
    use crate::*;
    use aoc_util::{get_test_number_text_rows, get_text_rows};

    #[test]
    fn part_1_test() {
        let contents = get_text_rows(false);
        let v = part_1(&contents);
        assert_eq!(v, 16);
    }

    #[test]
    fn part_1_test2() {
        let contents = get_test_number_text_rows(2);
        let v = part_1(&contents);
        assert_eq!(v, 62);
    }

    #[test]
    fn part_2_test() {
        let contents = get_test_number_text_rows(3);
        let one_line = contents.join("");
        let v = part_2(&one_line);
        assert_eq!(v, 16);
    }
}
