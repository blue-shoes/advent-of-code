use std::{collections::HashMap, fs};

fn main() {
    let filepath = "inputs/day_11/inputs.txt";
    
    let seq: String = fs::read_to_string(filepath).expect("Should have read file");

    let lines: Vec<&str> = seq.split("\n").collect();

    let mut path_map: HashMap<&str, Vec<&str>> = HashMap::new();

    let mut rev_map: HashMap<&str, Vec<&str>> = HashMap::new();

    for line in &lines {
        let sp1: Vec<&str> = line.split(":").collect();
        let sp2: Vec<&str> = sp1[1].trim().split_whitespace().collect();

        let r_sp2 = sp2.clone();
        path_map.insert(sp1[0], sp2);

        for d in &r_sp2 {

            let mut m = rev_map.entry(d).or_insert_with(||Vec::new());
            m.push(sp1[0])

        }
    }

    let paths: u64 = part_one(&rev_map);
    println!("There are {paths} paths from you to out." );

    let paths: u64 = part_two(&path_map);
    println!("There are {paths} paths from svr to out that pass through dac and fft." );

}

fn part_two(path_map: &HashMap<&str, Vec<&str>>) -> u64 {
    let start = "biz";

    let path: Vec<&str> = Vec::new();
    
    recursive_named_paths(start, path_map, &path)
    //sum
}

//fn named_paths(node: &str, path_map: &HashMap<&str, Vec<&str>>, path: &Vec<&str>, dp:&mut HashMap<&str,u64>) {
//    if node == "out" {
//
//    }
//}

fn recursive_named_paths(node: &str, path_map: &HashMap<&str, Vec<&str>>, path: &Vec<&str>) -> u64 {
    if node == "fft" {
        //if !path.contains(&"fft") {
            println!("{path:?}");
            return 1;
        //} else {
        //    return 0;
        //}
    } else if node == "out" {
        return 0;
    } else if path.len() == 3 {
        println!("three {path:?}");
    }

    if path.contains(&node) {
        println!("--LOOP--");
    }

    let mut sum = 0;

    let mut path = path.clone();
    path.push(node);
    //println!("{node}");
    let children = path_map.get(node).expect("Should have child nodes.");
    for next in children {
        sum += recursive_named_paths(next, path_map, &path);
        
    }

    sum
}

/*fn recursive_named_paths_dyn<'a>(node: &'a str, path_map: &'a HashMap<&str, Vec<&str>>, path: &Vec<&str>, result_counts: &HashMap<&'a str, u64>) -> (u64, HashMap<&'a str, u64>){

    if node == "out" {
        if path.contains(&"dac") && path.contains(&"fft") {
            return (1, result_counts);
        } else {
            return (0, result_counts);
        }
    }

    if result_counts.contains_key(node) {
        return (*result_counts.get(node).expect("Already checked."), result_counts);
    }

    let mut sum = 0;

    let mut path = path.clone();
    path.push(node);

    let children = path_map.get(node).expect("Should have child nodes.");

    let mut counts: HashMap<&str, u64> = HashMap::new();

    for next in children {
        let (s, rc) = recursive_named_paths(next, path_map, &path, &result_counts);
        
        for (k, v) in rc.iter() {
            counts.insert(k, *v);
        }

        sum += s;
    }

    counts.insert(node, sum);

    (sum, counts)
}*/

fn part_one(path_map: &HashMap<&str, Vec<&str>>) -> u64 {
    //let mut paths: u64 = 0;

    let start = "fft";

    recursive_paths(start, path_map)
}

fn recursive_paths(node: &str, path_map: &HashMap<&str, Vec<&str>>) -> u64 {
    if node == "svr" {
        return 1;
    } 
    let mut sum: u64 = 0;

    //println!("{node}");
    let children = match path_map.get(node) {
        Some(children)=> children,
        None => return 0
    };

    for next in children {
        sum += recursive_paths(next, path_map);
    }

    sum
}