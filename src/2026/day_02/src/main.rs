use std::collections::HashMap;

use aoc_util::Cli;
use clap::Parser;

fn main() {
    let cli = Cli::parse();

    let contents = aoc_util::get_text_rows(cli.fullinput);

    let dist = part_1(&contents[0]);
    println!("Part 1 distance: {}", dist);

    let dist = part_2(&contents[0]);
    println!("Part 2 distance: {}", dist);
}

fn part_1(program: &String) -> usize {
    let order: Vec<(usize, char)> = "roygbv".chars().enumerate().collect();

    let idx_map: HashMap<char, usize> = order.into_iter().map(|data| (data.1, data.0)).collect();

    let mut last_idx = 0usize;

    let mut dist = 0;
    for step in program.chars() {
        let idx = match idx_map.get(&step) {
            Some(v) => v,
            None => panic!("Did not match char {}", step),
        };

        if *idx == last_idx {
            dist += 6;
            continue;
        } else if *idx > last_idx {
            dist += idx - last_idx;
        } else {
            dist += 6 + idx - last_idx;
        }
        last_idx = *idx;
    }

    dist
}

fn part_2(program: &String) -> usize {
    let mut count_map = HashMap::new();

    for id in program.chars() {
        count_map
            .entry(id)
            .and_modify(|count| *count += 1)
            .or_insert(1usize);
    }

    let order: Vec<(usize, char)> = "roygbv".chars().enumerate().collect();
    let idx_map: HashMap<char, usize> = order.into_iter().map(|data| (data.1, data.0)).collect();

    let mut dist = 0usize;
    let mut last_idx = 0usize;

    let mut seen_char = vec![];

    while seen_char.len() < count_map.len() {
        let mut char_to_dele = Option::None;
        let mut max_step = 0usize;
        for step in count_map.keys() {
            if seen_char.contains(step) {
                continue;
            }
            let step_idx = match idx_map.get(&step) {
                Some(v) => v,
                None => panic!("Did not match char {}", step),
            };
            if *step_idx == last_idx {
                max_step = 6;
                char_to_dele = Some(step);
                break;
            } else if *step_idx > last_idx && (step_idx - last_idx) > max_step {
                max_step = step_idx - last_idx;
                char_to_dele = Some(step);
            } else if *step_idx < last_idx && 6 + step_idx - last_idx > max_step {
                max_step = 6 + step_idx - last_idx;
                char_to_dele = Some(step);
            }
        }
        if char_to_dele.is_none() {
            panic!("Unable to find char to delete");
        }

        dist += max_step;
        dist += (count_map.get(char_to_dele.unwrap()).unwrap() - 1) * 6;

        seen_char.push(*char_to_dele.unwrap());
        last_idx = *idx_map.get(char_to_dele.unwrap()).unwrap();
    }

    dist
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn part_1_test_1() {
        let v = part_1(&"obbvb".to_string());

        assert_eq!(v, 16);
    }

    #[test]
    fn part_1_test_2() {
        let v = part_1(&"roygbv".to_string());

        assert_eq!(v, 11);
    }

    #[test]
    fn part_1_test_3() {
        let v = part_1(&"vbgyor".to_string());

        assert_eq!(v, 30);
    }

    #[test]
    fn part_1_test_4() {
        let v = part_1(&"vvvvvv".to_string());

        assert_eq!(v, 35);
    }

    #[test]
    fn part_2_test_1() {
        let v = part_2(&"rybryb".to_string());
        assert_eq!(v, 32)
    }

    #[test]
    fn part_2_test_2() {
        let v = part_2(&"vrvbvg".to_string());
        assert_eq!(v, 33)
    }

    #[test]
    fn part_2_test_3() {
        let v = part_2(&"groovyyoyo".to_string());
        assert_eq!(v, 55)
    }

    #[test]
    fn part_2_test_4() {
        let v = part_2(&"roygbvroygbvroygbv".to_string());
        assert_eq!(v, 103)
    }
}
