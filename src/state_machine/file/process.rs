use std::fs::File;
use std::io::{BufReader, Read};

pub struct FileMetadata {
    pub file_path: String,
    pub file_contents: String,
}

fn print_contents(fl: FileMetadata) {
    println!("file path: {:?}", fl.file_path);
    let mut data = String::new();
    let f = File::open(fl.file_path).expect("Should be able to open `{FilePath}`");
    let mut br = BufReader::new(f);
    br.read_to_string(&mut data)
        .expect("Should be able to read to string");
    println!("data: {}", data);
}

pub fn process_data(fl: FileMetadata) -> String {
    let mut data = String::new();
    let f = File::open(fl.file_path).expect("Should be able to open `{FilePath}`");
    let mut br = BufReader::new(f);
    br.read_to_string(&mut data)
        .expect("Should be able to read to string");
    println!("{:?}", data);
    return data;
}

pub fn main() -> String {
    let fl = FileMetadata {
        file_path: String::from(""),
        file_contents: String::from(""),
    };
    return process_data(fl);
}
