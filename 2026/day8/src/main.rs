use std::{collections::HashMap, io::stdin, ops::Sub};

use regex::Regex;

fn part_1(input: &str) {
    let re = Regex::new(r"Seed: (\S+)\sPassword start: (\d+)\sPassword length: (\d+)").unwrap();

    let (seed, start, length) = re
        .captures_iter(input)
        .map(|c| c.extract())
        .map(|(_, [seed, start, length])| {
            (
                seed,
                start.parse::<usize>().unwrap() - 1,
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
        n += 1;
    }

    println!(
        "{}",
        str.chars().skip(start).take(length).collect::<String>()
    );
}

fn calc_passcode(seed: &str, start: usize, len: usize) -> String {
    let mut str = if start < seed.len() {
        seed[start..(start + len).min(seed.len())].to_string()
    } else {
        String::new()
    };

    if str.len() == len {
        return str;
    }

    let start = (start + str.len()) - seed.len();
    let len = len - str.len();

    let mut n = (1 + (8 * start)).isqrt().sub(1).div_euclid(2);
    while (n * (n + 1)).div_ceil(2) < start + len {
        let next_n = n + 1;
        let segment_start = (n * (n + 1)).div_ceil(2);
        let segment_end = (next_n * (next_n + 1)).div_ceil(2);
        let segment_len = segment_end - segment_start;

        let truncate_start = start.saturating_sub(segment_start);
        let truncate_length = (segment_end).min(start + len) - segment_start - truncate_start;

        let ret = calc_passcode(seed, n, segment_len)
            .chars()
            .rev()
            .collect::<String>();
        str += &ret[truncate_start..truncate_start + truncate_length];

        n = next_n;
    }

    str
}

fn part_2(input: &str) {
    let re = Regex::new(r"Seed: (\S+)\sPassword start: (\d+)\sPassword length: (\d+)").unwrap();

    let (seed, start, length) = re
        .captures_iter(input)
        .map(|c| c.extract())
        .map(|(_, [seed, start, length])| {
            (
                seed,
                start.parse::<usize>().unwrap() - 1,
                length.parse::<usize>().unwrap(),
            )
        })
        .next()
        .unwrap();

    println!("{}", calc_passcode(seed, start, length));
}

fn main() {
    let input = stdin()
        .lines()
        .map(|l| l.unwrap())
        .collect::<Vec<_>>()
        .join("\n");

    // part_1(&input);
    part_2(&input);
}
