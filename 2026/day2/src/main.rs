use std::io::{self, Read};

use itertools::Itertools;

fn part1(input: &str) {
    input.lines().for_each(|line| {
        let res = line.trim().chars().fold(0, |pos, action| {
            let normalized_pos = pos % 6;

            let next_normalized_pos = match action {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                c => panic!("bad character {}", c),
            };

            pos + if normalized_pos >= next_normalized_pos {
                6 - normalized_pos + next_normalized_pos
            } else {
                next_normalized_pos - normalized_pos
            }
        });
        println!("{}", res);
    });
}

fn part2(input: &str) {
    let res = input
        .trim()
        .chars()
        .sorted_by_key(|k| match k {
            'r' => 0,
            'o' => 5,
            'y' => 4,
            'g' => 3,
            'b' => 2,
            'v' => 1,
            c => panic!("bad character {}", c),
        })
        .collect::<String>();
    part1(res.as_str())
}

fn main() -> Result<(), std::io::Error> {
    let mut stdin = io::stdin();

    let mut input = String::new();
    stdin.read_to_string(&mut input)?;

    part1(&input);
    part2(&input);

    Ok(())
}
