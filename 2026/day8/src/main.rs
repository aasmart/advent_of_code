use std::io::stdin;

use regex::Regex;

fn part_1(input: &str) {
    let re = Regex::new(r"Seed: (\S+)\sPassword start: (\d+)\sPassword length: (\d+)").unwrap();

    let (seed, start, length) = re
        .captures_iter(input)
        .map(|c| c.extract())
        .map(|(_, [seed, start, length])| {
            (
                seed,
                start.parse::<usize>().unwrap(),
                length.parse::<usize>().unwrap(),
            )
        })
        .next()
        .unwrap();

    let mut str = seed.to_string();
    let mut n = 0;
    while str.len() < start + length {
        str.push_str(
            &str.chars()
                .skip(n)
                .take(n + 1)
                .collect::<String>()
                .chars()
                .rev()
                .collect::<String>(),
        );
        println!("{}", n);
        n += 1;
    }

    println!(
        "{}",
        str.chars().skip(start - 1).take(length).collect::<String>()
    );
}
fn main() {
    let input = stdin()
        .lines()
        .map(|l| l.unwrap())
        .collect::<Vec<_>>()
        .join("\n");

    part_1(&input);
}
