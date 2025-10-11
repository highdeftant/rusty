use std::fs;
use std::env;
use std::io;

fn main() -> io::Result<()> {

    let args: Vec<String> = env::args().collect();
    let entries = fs::read_dir("/home/gh0st/Downloads"); // Result<DirEntry, e>
    let mut filenames: Vec<String> = Vec::new();

    // Converter for entries in read_dir()
    for entry in entries? {
        let file = entry?;
        let conversion = file.file_name().into_string(); //converts OsString > String
        if let Ok(conversion) = conversion { //if conversion is success, push to vec
            filenames.push(conversion);
        }
    }

    match_args(&args[1], &filenames);
    Ok(())
}

fn match_args(search: &String, list: &Vec<String>) {

    for item in list {
        if search == item {
            println!("File Found: {}", item);
        }
    }
}
