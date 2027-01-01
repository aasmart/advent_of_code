use std::{io::stdin, ops::Sub};

use regex::Regex;

// calculates a passcode given some seed, and then a start and length of that passcode
//
// The idea behind this algorithm is that given some range of string [start, start + len),
// then that range must have come from some prior part of the string. How do we find where
// it came from?
//
// Because we add strings of length 1, 2, 3, and so on, the length of the string will be
// seed.len() + 1 + 2 + 3 + 4 + ...; thus, if I ask for the string that starts at seeds.len() + 1 + 2,
// I am asking for the first character of the string generated from the n=2 expansion. Now how do
// you compute the expansion that it came from?
//
// Given the index k, we want to find an n such that k = seeds.len() + n * (n + 1) / 2. The second
// half of the term comes from the common formula to find the sum of numbers from 1..n. This can
// be solved for with the quadratic equation.
//
// We can then perform this algorithm recursively, with the base cases being segments that are composed
// of part of the seed.
//
// The algorithm works on the unit of added segments, and a string of len can be composed of
// multiple segments. This leads to some math with having to build up the right segments, but
// that's not needed to understand the core idea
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

fn part_2(input: &str, start_offset: usize) {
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

    println!("{}", calc_passcode(seed, start + start_offset, length));
}

fn main() {
    let input = stdin()
        .lines()
        .map(|l| l.unwrap())
        .collect::<Vec<_>>()
        .join("\n");

    part_2(&input, 0);
    part_2(&input, 100000000000000);
}
