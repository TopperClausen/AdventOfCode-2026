mod reader;

use reader::file_reader::read_file;

fn main() {
    let lines: Vec<String> = read_file("input.txt");
    let input: &String = lines.first().expect("no element was found");

    task_one(input);

    let instructions = task_two(input);

    let joined: String = instructions.iter().copied().collect();
    task_one(&joined); // call again to get distance from instructions
}
fn task_one(input: &String) {
    let sequence = ["r", "o", "y", "g", "b", "v"]; //"roygbv";
    let mut pos: usize = 0;

    let mut total_steps: usize = 0;
    for char in input.chars() {
        let response = step(char, &sequence, &mut pos);
        total_steps += response;
    }

    println!("{total_steps}");
}

fn step(color: char, sequence: &[&str; 6], pos: &mut usize) -> usize {
    let target = sequence
        .iter()
        .position(|&c| c == color.to_string())
        .expect("failed to find");
    let distance = (target + 6 - *pos - 1) % 6 + 1;
    *pos = target;
    return distance;
}

fn task_two(input: &String) -> Vec<char> {
    let order = ['r', 'v', 'b', 'g', 'y', 'o'];

    let mut instructions: Vec<char> = input.chars().collect(); // line to sort
    instructions.sort_by_key(|c| order.iter().position(|pos| pos == c).unwrap());

    return instructions;
}
