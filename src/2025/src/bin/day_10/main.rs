use std::time::Instant;
use std::collections::VecDeque;
use std::fs;
use regex::Regex;

#[derive(Debug)]
struct Button {
    affects: Vec<bool>
}

enum JoltageCheck {
    TooLow,
    TooHigh,
    Match
}

#[derive(Debug)]
struct Machine {
    target: Vec<bool>,
    buttons: Vec<Button>,
    joltages: Vec<u16>
}


impl Machine {
    fn new(desc_line: &str) -> Machine {
        let re_1 = Regex::new(r"\[(.*)\] (.*) \{(.*)\}").unwrap();
        let caps = re_1.captures(desc_line).unwrap();
        let l = caps.get(1).unwrap().as_str();

        let num_lights = l.len();
        let target = l.chars().into_iter()
                                .map(|c| c == '#')
                                .collect();
        
        let buttons_str = caps.get(2).unwrap().as_str();
        let re_2 = Regex::new(r"\(([\d|\,]+?)\)").unwrap();
        let b_m = re_2.captures_iter(buttons_str).map(|c|c.extract());

        let mut buttons: Vec<Button> = Vec::new();
        for (_, [b]) in b_m {

            let mut action: Vec<bool> = vec![false; num_lights];
            let b_a: Vec<&str> = b.split(",").collect();
            for a in &b_a {
                let a_idx: usize = a.parse().unwrap();
                action[a_idx] = true;
            }
            let button = Button{affects: action};
            buttons.push(button);
        }

        let j_vec: Vec<&str> = caps.get(3).unwrap().as_str().split(",").collect();
        let joltages = j_vec.iter()
                        .map(|j| j.parse::<u16>().unwrap())
                        .collect();

        Machine{target:target, buttons:buttons, joltages: joltages}
    }

    fn matches_target(&self, pushes: &Vec<usize>) -> bool {
        let mut status = vec![false; self.target.len()];
        for p in pushes {
            let b = &self.buttons[*p];
            for (idx, a) in b.affects.iter().enumerate() {
                if *a {
                    status[idx] = !status[idx];
                }
            }
        }
        status == self.target
    }

    fn joltage_check(&self, pushes: &Vec<u64>) -> JoltageCheck {
        let mut j_status: Vec<u16> = vec![0; self.target.len()];
        for (idx, p) in pushes.iter().enumerate() {
            let b = &self.buttons[idx];
            for (idx, a) in b.affects.iter().enumerate() {
                if *a {
                    j_status[idx] += *p as u16;
                }
            }
        }

        for (idx, j) in j_status.iter().enumerate() {
            if *j < self.joltages[idx] {
                return JoltageCheck::TooLow;
            }
            if *j > self.joltages[idx] {
                return JoltageCheck::TooHigh;
            }
        }
        JoltageCheck::Match
    }
}

fn main() {
    let filepath = "inputs/day_10/test.txt";
    
    let seq: String = fs::read_to_string(filepath).expect("Should have read file");

    let lines: Vec<&str> = seq.split("\n").collect();

    let mut machines: Vec<Machine> = Vec::new();

    for line in &lines {
        let m = Machine::new(line);
        machines.push(m);
    }

    let fewest_pushes = part_one(&machines);
    println!("Fewest buttons for correct config is {fewest_pushes}");

    let start = Instant::now();
    let fewest_pushes = part_two(&machines);
    println!("Part two took {:?}", start.elapsed());
    println!("Fewest buttons for correct joltage conditions is {fewest_pushes}");
}

fn part_two(machines: &Vec<Machine>) -> u64 {
    let mut sum = 0;

    for (idx, m) in machines.iter().enumerate() {
        //println!("Solving machine {idx}");
        //sum += get_minimum_joltage_pushes(m);
        println!("lights: {}, buttons: {}", m.target.len(), m.buttons.len());
        
    }

    sum
}

fn get_minimum_joltage_pushes(m: &Machine) -> u64 {
    0
    /*let mut max_pushes: Vec<u64> = vec![0; m.buttons.len()];
    for (b_idx, b) in m.buttons.iter().enumerate() {
        let mut j_affects = Vec::new();
        for (j_idx, a) in b.affects.iter().enumerate() {
            if *a {
                j_affects.push(m.joltages[j_idx] as u64);
            }
        }
        max_pushes[b_idx] = *j_affects.iter().min().expect("got minimum");
    }

    let mut outcomes: VecDeque<Vec<u64>> = VecDeque::new();

    outcomes.push_back(vec![0; m.buttons.len()]);

    loop {
        let list_size = outcomes.len();
        //println!("{list_size}");
        for _ in 0..list_size {
            let c = outcomes.pop_front().unwrap();
            //let last_b = c[c.len()-1];
            for i in 0..m.buttons.len() {
                let mut c_n: Vec<u64> = c.clone();
                if c_n[i] + 1 > max_pushes[i] {
                    continue;
                }
                //println!("{c_n:?}");
                c_n[i] += 1;
                match m.joltage_check(&c_n) {
                    JoltageCheck::Match => {println!("{c_n:?}"); return c_n.iter().sum()},
                    JoltageCheck::TooLow => outcomes.push_back(c_n),
                    JoltageCheck::TooHigh => ()
                }
            }
        }
        if outcomes.len() == 0 {
            panic!("Couldn't find valid combination!");
        }
    }*/
    
}

fn part_one(machines: &Vec<Machine>) -> u64 {
    let mut sum = 0;
    for m in machines {
        sum += get_minimum_pushes(m);
    }
    sum
}

fn get_minimum_pushes(m: &Machine) -> u64 {
    let mut outcomes: VecDeque<Vec<usize>> = VecDeque::new();

    for i in 0..m.buttons.len() {
        let v: Vec<usize> = vec![i];
        if m.matches_target(&v) {
            return 1;
        }
        outcomes.push_back(v);
    }

    loop {
        let list_size = outcomes.len();
        for _ in 0..list_size {
            let c = outcomes.pop_front().unwrap();
            let last_b = c[c.len()-1];
            for i in last_b+1..m.buttons.len() {
                let mut c_n: Vec<usize> = c.clone();
                c_n.push(i);
                //println!("{c_n:?}");

                if m.matches_target(&c_n) {
                    //println!("----{c_n:?}");
                    return c_n.len() as u64;
                }
                outcomes.push_back(c_n);
            }
        }
        if outcomes.len() == 0 {
            panic!("Couldn't find valid combination!");
        }
    }
}