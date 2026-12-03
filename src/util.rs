use std::fs::File;
use std::io;
use std::io::{BufRead, Read};
use std::path::Path;

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

pub fn read_complete_input(path: &str) -> Result<String, std::string::FromUtf8Error> {
    let mut file_buf = Vec::new();

    File::open(path)
        .unwrap()
        .read_to_end(&mut file_buf)
        .unwrap();

    String::from_utf8(file_buf)
}

pub fn read_input_with_custom_parser(path: &str) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();
    result
}

pub fn read_input_into_string_vec(path: &str) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();

    if let Ok(lines) = read_lines(path) {
        // Consumes the iterator, returns an (Optional) String
        for line in lines.flatten() {
            // dbg!(&line);
            result.push(line);
        }
    }

    result
}
