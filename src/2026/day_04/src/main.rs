use aoc_util::get_text_rows;
use regex::Regex;

fn main() {
    let contents = get_text_rows(true);
    let v = part_1(&contents);

    println!("Part 1 total instrutions: {v}");
}

fn part_1(contents: &Vec<String>) -> usize {
    let mut count = 0;
    for ser in contents {
        for i in 1..ser.len() {
            let mut ser_test = ser.clone();
            let modulo = ser.len() % i;
            if modulo != 0 {
                ser_test.push_str(&String::from("?".repeat(i - modulo)))
            };
            let test_str = convert_to_regex(&ser_test, i);
            if test_str.is_match(ser_test.as_str()) {
                count += i;
                break;
            } else if i == ser.len() - 1 {
                count += ser.len();
                break;
            }
        }
    }
    count
}

fn convert_to_regex(serid: &str, idx: usize) -> Regex {
    let mut v = String::from("^(");
    for (i, c) in serid[..idx].chars().enumerate() {
        if c == '?' {
            let mut n = 1;
            loop {
                if i + idx * n >= serid.len() {
                    v.push_str("\\?");
                    break;
                } else {
                    let c2 = serid.chars().nth(i + idx * n).unwrap();
                    if c2 != '?' {
                        let s = format!("[{}|\\?]", c2);
                        v.push_str(s.as_str());
                        break;
                    }
                }
                n += 1;
            }
        } else {
            let s = format!("[{}|\\?]", c);
            v.push_str(s.as_str());
        }
    }
    v.push_str(")+$");
    Regex::new(v.as_str()).unwrap()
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
}
