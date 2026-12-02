mod reader;

use reader::file_reader::read_file;

fn main() {
    let lines: Vec<String> = read_file("input.txt");
    let input:&String  = lines.first().expect("no element was found");
    let part = ["r", "o", "y", "g", "b", "v"]; //"roygbv";
    let mut pos: usize = 0;
    

    let mut total_steps: usize = 0;
    for char in input.chars() {
        let response = step(char, &part, &mut pos);
        total_steps += response;
    }

    println!("{total_steps}");
}

fn step(color: char, part: &[&str; 6], pos: &mut usize) -> usize {
    let target = part.iter().position(|&c| c == color.to_string()).expect("failed to find");
    let distance = (target + 6 - *pos - 1) % 6 + 1;
    *pos = target;
    return distance;
}
