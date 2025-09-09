use std::fs;
use std::env;

fn main() {
    let dirs = fs::read_dir("/home/gh0st/Downloads").unwrap();

    let args: Vec<String> = env::args().collect();

    for path in dirs {
        match arg {

        }
        println!("Path: {}", path.unwrap().path().display());
    }
}
