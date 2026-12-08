use std::{
    collections::{HashMap, VecDeque},
    io::stdin,
};

use regex::Regex;

#[derive(Clone, Copy, Debug)]
struct Pos {
    x: i32,
    y: i32,
}

#[derive(Debug)]
enum ComputedFrom {
    Exact(Pos),
    Offset(Pos, String),
    Between(String, String),
}

fn part1(input: &str) {
    let exact_location_re = Regex::new(r"(.*) is at (\d+),(\d+)").unwrap();
    let offset_re = Regex::new(r"(.*) is ([+-]\d+),([+-]\d+) from (.*)").unwrap();
    let between_re = Regex::new(r"(.*) is between (.*) and (.*)").unwrap();

    let mut adjlist: HashMap<String, Vec<String>> = HashMap::new();
    let mut num_incoming: HashMap<String, u32> = HashMap::new();
    let mut operation: HashMap<String, ComputedFrom> = HashMap::new();

    let mut bfs: VecDeque<String> = VecDeque::new();

    exact_location_re
        .captures_iter(input)
        .map(|c| c.extract())
        .for_each(|(_, [id, x, y])| {
            operation.insert(
                id.to_string(),
                ComputedFrom::Exact(Pos {
                    x: x.parse::<i32>().unwrap(),
                    y: y.parse::<i32>().unwrap(),
                }),
            );
            bfs.push_back(id.to_string());
        });

    offset_re
        .captures_iter(input)
        .map(|c| c.extract())
        .for_each(|(_, [to, x, y, from])| {
            operation.insert(
                to.to_string(),
                ComputedFrom::Offset(
                    Pos {
                        x: x.parse::<i32>().unwrap(),
                        y: y.parse::<i32>().unwrap(),
                    },
                    from.to_string(),
                ),
            );

            num_incoming
                .entry(to.to_string())
                .and_modify(|e| *e += 1)
                .or_insert(1);

            adjlist
                .entry(from.to_string())
                .and_modify(|e| (*e).push(to.to_string()))
                .or_insert(vec![to.to_string()]);
        });

    between_re
        .captures_iter(input)
        .map(|c| c.extract())
        .for_each(|(_, [to, a, b])| {
            if operation.contains_key(to) {
                return;
            }

            operation.insert(
                to.to_string(),
                ComputedFrom::Between(a.to_string(), b.to_string()),
            );

            num_incoming
                .entry(to.to_string())
                .and_modify(|e| *e += 2)
                .or_insert(2);

            adjlist
                .entry(a.to_string())
                .and_modify(|e| (*e).push(to.to_string()))
                .or_insert(vec![to.to_string()]);
            adjlist
                .entry(b.to_string())
                .and_modify(|e| (*e).push(to.to_string()))
                .or_insert(vec![to.to_string()]);
        });

    let mut locations: HashMap<String, Pos> = HashMap::new();
    while let Some(front) = bfs.pop_front() {
        println!("visitng {}", front);
        locations.insert(
            front.clone(),
            match &operation[&front] {
                ComputedFrom::Exact(pos) => *pos,
                ComputedFrom::Offset(offset, from) => {
                    let from_pos = &locations[from];
                    Pos {
                        x: from_pos.x + offset.x,
                        y: from_pos.y + offset.y,
                    }
                }
                ComputedFrom::Between(btw1, btw2) => {
                    println!("btw {} {}", btw1, btw2);
                    let pos1 = &locations[btw1];
                    let pos2 = &locations[btw2];

                    Pos {
                        x: (pos1.x + pos2.x) / 2,
                        y: (pos1.y + pos2.y) / 2,
                    }
                }
            },
        );

        adjlist
            .get(&front)
            .unwrap_or(&Vec::new())
            .iter()
            .for_each(|neighbor| {
                num_incoming.entry(neighbor.clone()).and_modify(|e| *e -= 1);

                if num_incoming[neighbor] == 0 {
                    bfs.push_back(neighbor.clone());
                }
            })
    }

    println!("{:?}", locations["SHOVEL"]);
    println!("{:?}", locations["PHP"]);
}

fn main() {
    let input = stdin()
        .lines()
        .map(|l| l.unwrap())
        .collect::<Vec<_>>()
        .join("\n");

    part1(&input);
}
