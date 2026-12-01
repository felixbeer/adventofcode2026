use std::collections::BTreeMap;
use std::collections::HashMap;

use std::fs;
use std::io;

struct Occurence {
    id: String,
    count: u32,
}

fn main() {
    let content = fs::read_to_string("inputs/day1.txt").expect("Failed to read input file");

    let lines = content.lines();

    let mut occurences: HashMap<&str, u32> = HashMap::new();

    lines.for_each(|line| {
        let value = occurences.get(line);
        if value.is_none() {
            occurences.insert(line, 1);
        } else {
            occurences.insert(line, value.unwrap() + 1);
        }
    });

    let mut sorted: Vec<(&&str, &u32)> = occurences.iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(b.1));

    println!("highest number sum: {}", sum(sorted));

    let mut sorted: Vec<(&&str, &u32)> = occurences.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    println!("lowest number sum: {}", sum(sorted));
}

fn sum(mut sorted: Vec<(&&str, &u32)>) -> u32 {
    let mut total = 0;
    for _ in 0..3 {
        let number: u32 = sorted.pop().unwrap().0.parse::<u32>().unwrap();
        if total == 0 {
            total = number;
        } else {
            total = total * number;
        }
        println!("{number}");
    }

    return total;
}
