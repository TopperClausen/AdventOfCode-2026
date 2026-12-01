mod reader;

use reader::file_reader::read_file;

fn main() {
    let ids = read_file("input.txt");

    let mut counts: Vec<(i64, usize)> = Vec::new();

    // Main task
    for id in &ids {
        let num: i64 = id.trim().parse().expect("NaN");
        match counts.iter_mut().find(|(k, _)| *k == num) {
            Some((_, count)) => *count += 1,
            None => counts.push((num, 1)),
        }
    }

    counts.sort_by(|a, b| b.1.cmp(&a.1));

    let top3: &[(i64, usize)] = &counts[..3.min(counts.len())];

    for (num, count) in top3 {
        println!("{num} : {count}");
    }

    // Bonus task

    let result = top3.iter().try_fold(1i64, |acc, (num, _)| acc.checked_mul(*num)).expect("overflow");
    println!("result 1: {result}");

    counts.sort_by(|a, b| a.1.cmp(&b.1));

    let bottom3: &[(i64, usize)] = &counts[..3.min(counts.len())];

    for (num, count) in bottom3 {
        println!("{num} : {count}");
    }

    let result2 = bottom3.iter().try_fold(1i64, |acc, (num, _)| acc.checked_mul(*num)).expect("overflow");
    println!("result 2: {result2}");

}