use clap::Parser;
use std::{env, fs};

#[derive(Parser)]
pub struct Cli {
    #[arg(short, long)]
    pub fullinput: bool,
}

pub fn get_text_rows(full_input: bool) -> Vec<String> {
    let file = if full_input { "input.txt" } else { "test.txt" };
    let prefix = if full_input { "" } else { "../" };

    let day_id = &get_exe_name()[..6];

    let filepath = format!("{}inputs/{}/{}", prefix, day_id, file);
    //println!("PWD is {:?}", env::current_dir().ok());
    //println!("File path is {}", filepath);
    let seq = fs::read_to_string(filepath).expect("Should have read file");

    seq.split("\n")
        .map(String::from)
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn get_test_number_text_rows(test_num: u8) -> Vec<String> {
    let file = format!("test{}.txt", test_num);
    let day_id = &get_exe_name()[..6];

    let filepath = format!("../inputs/{}/{}", day_id, file);
    //println!("PWD is {:?}", env::current_dir().ok());
    //println!("File path is {}", filepath);
    let seq = fs::read_to_string(filepath).expect("Should have read file");

    seq.split("\n")
        .map(String::from)
        .filter(|s| !s.is_empty())
        .collect()
}

fn get_exe_name() -> String {
    env::current_exe()
        .expect("Can't get exe")
        .file_name()
        .expect("Can't get file name")
        .to_string_lossy()
        .into_owned()
}

pub fn string_vec_to_i32(svec: &Vec<String>) -> Vec<i32> {
    svec.iter().map(|s| s.parse::<i32>().unwrap()).collect()
}

pub fn string_vec_to_2d_map(svec: &Vec<String>, true_char: char) -> Vec<Vec<bool>> {
    let mut array: Vec<Vec<bool>> = vec![vec![false; svec[0].len()]; svec.len()];
    for (i, l) in svec.iter().enumerate() {
        for (j, c) in l.chars().enumerate() {
            array[i][j] = c == true_char;
        }
    }
    array
}
