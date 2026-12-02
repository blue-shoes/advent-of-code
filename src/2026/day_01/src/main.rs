use std::collections::HashMap;

use aoc_util::Cli;
use clap::Parser;

fn main() {
    let cli = Cli::parse();

    let contents = aoc_util::get_text_rows(cli.fullinput);
    let v = part_1(&contents);

    println!("Part 1 answer: {}", v);

    let v = part_2(&contents);
    println!("Part 2 answer: {}", v);
}

fn get_sorted(contents: &Vec<String>) -> Vec<(i32, i32)> {
    let vals = aoc_util::string_vec_to_i32(contents);
    let mut count_map = HashMap::new();

    for id in vals {
        count_map
            .entry(id)
            .and_modify(|count| *count += 1)
            .or_insert(1i32);
    }

    let mut sorted: Vec<(i32, i32)> = count_map
        .iter()
        .map(|(k, v)| return (k.clone(), v.clone()))
        .collect();
    sorted.sort_by(|a, b| a.1.cmp(&b.1));
    sorted
}

fn part_1(contents: &Vec<String>) -> i32 {
    let mut sorted = get_sorted(contents);
    sorted.reverse();

    let top_three = &sorted[..3];
    top_three.iter().map(|s| s.0).into_iter().product()
}

fn part_2(contents: &Vec<String>) -> i32 {
    let sorted = get_sorted(contents);

    let top_three = &sorted[..3];
    top_three.iter().map(|s| s.0).into_iter().product()
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn part_1_test() {
        let path = env::current_dir().unwrap();

        match env::set_current_dir(path.parent().unwrap()) {
            Ok(_) => (),
            Err(_) => panic!("Error setting current dir"),
        };

        let contents = aoc_util::get_text_rows(false);
        let v = part_1(&contents);

        assert_eq!(v, 186276);
    }

    #[test]
    fn part_2_test() {
        let contents = aoc_util::get_text_rows(false);
        let v = part_2(&contents);

        assert_eq!(v, 193050);
    }
}
