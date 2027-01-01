use std::{
    collections::{HashSet, VecDeque},
    hash::Hash,
    ops::Rem,
};

use itertools::Itertools;
use regex::Regex;

#[derive(Debug, Hash, Eq, PartialEq)]
enum Button {
    Append(String),
    Multiply(u32),
    Divide(u32),
    Substitute(String, String),
    Octal,
    Backspace,
}

fn parse_buttons(input: &str) -> Vec<Button> {
    let re = Regex::new(r"\[([^\[\]]*)\]").unwrap();
    re.captures_iter(input)
        .map(|c| c.extract())
        .map(|(_, [button])| {
            if let Some(suffix) = button.strip_prefix("*") {
                Button::Multiply(suffix.parse::<u32>().unwrap())
            } else if let Some(suffix) = button.strip_prefix("/") {
                Button::Divide(suffix.parse::<u32>().unwrap())
            } else if button == "oct" {
                Button::Octal
            } else if button == "bksp" {
                Button::Backspace
            } else if button.contains("->") {
                let mut split = button.split("->");
                Button::Substitute(
                    split.next().unwrap().to_string(),
                    split.next().unwrap().to_string(),
                )
            } else {
                Button::Append(button.to_string())
            }
        })
        .collect::<Vec<_>>()
}

fn find_reachable_nums(
    buttons: &[Button],
    max_depth: Option<usize>,
    max_num_length: Option<usize>,
) {
    let mut reachable_nums: HashSet<i32> = HashSet::new();

    let mut bfs = VecDeque::from(vec![(0, String::from("0"))]);
    while let Some((depth, next)) = bfs.pop_front() {
        if max_depth.is_some_and(|max_depth| depth >= max_depth) {
            continue;
        }

        // find all reachable nums from the current num by applying
        // the various operations
        let new_nums: Vec<String> = buttons
            .iter()
            .map(|button| {
                let mut next = next.to_string();
                match button {
                    Button::Append(n) => {
                        if next == "0" {
                            String::from(n)
                        } else {
                            next.push_str(n);
                            next
                        }
                    }
                    Button::Multiply(n) => (next.parse::<u32>().unwrap_or(0) * n).to_string(),
                    Button::Divide(n) => (next.parse::<u32>().unwrap_or(0) / n).to_string(),
                    Button::Substitute(replacee, replacer) => next.replace(replacee, replacer),
                    Button::Octal => {
                        let mut n = next.parse::<u32>().unwrap_or(0);
                        let mut res = 0;
                        let mut place = 1;
                        while n > 0 {
                            res += n.rem(8) * place;
                            place *= 10;
                            n /= 8
                        }
                        res.to_string()
                    }
                    Button::Backspace => {
                        next.pop();
                        if next.is_empty() {
                            String::from("0")
                        } else {
                            next
                        }
                    }
                }
            })
            .filter(|s| max_num_length.is_none() || s.len() <= max_num_length.unwrap())
            .filter(|s| !reachable_nums.contains(&s.parse::<i32>().unwrap()))
            .collect();

        // BUG: I missed that the second filter was clearing out the same n, but at a lower depth,
        // causing wrong answers for part 1. Changed it to a bfs to resolve this issue

        reachable_nums.extend(new_nums.iter().map(|s| s.parse::<i32>().unwrap()));
        bfs.extend(new_nums.into_iter().map(|s| (depth + 1, s)));
    }

    println!("{}", reachable_nums.iter().sum::<i32>())
}

fn main() {
    let input = std::io::stdin().lines().map(|s| s.unwrap()).join("");
    let buttons = parse_buttons(input.as_str());

    find_reachable_nums(&buttons, Some(3), None);
    find_reachable_nums(&buttons, None, Some(4));
}
