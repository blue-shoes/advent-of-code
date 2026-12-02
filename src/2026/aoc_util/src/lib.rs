use clap::Parser;
use std::{env, fs};

#[derive(Parser)]
pub struct Cli {
    #[arg(short, long)]
    pub fullinput: bool,
}

pub fn get_text_rows(full_input: bool) -> Vec<String> {
    let file = if full_input { "input.txt" } else { "test.txt" };

    let day_id = &get_exe_name()[..6];

    let filepath = format!("inputs/{}/{}", day_id, file);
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
