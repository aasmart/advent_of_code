use std::{
    collections::{HashMap, VecDeque},
    io::stdin,
};

use regex::Regex;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Pos {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone, Eq, PartialEq)]
enum Operation {
    AtPos(Pos),
    Offset(Pos, String),
    Between(String, String),
    ReverseBetween(String, String),
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct Edge {
    to: String,
    operation: Operation,
}

// TODO: does not actually work for part 2 :(
fn part1(input: &str) {
    let exact_location_re = Regex::new(r"(.*) is at (\d+),(\d+)").unwrap();
    let offset_re = Regex::new(r"(.*) is ([+-]\d+),([+-]\d+) from (.*)").unwrap();
    let between_re = Regex::new(r"(.*) is between (.*) and (.*)").unwrap();

    let mut adjlist: HashMap<String, Vec<Edge>> = HashMap::new();

    let mut bfs: VecDeque<Edge> = VecDeque::new();

    exact_location_re
        .captures_iter(input)
        .map(|c| c.extract())
        .for_each(|(_, [id, x, y])| {
            bfs.push_back(Edge {
                to: id.to_string(),
                operation: Operation::AtPos(Pos {
                    x: x.parse::<i32>().unwrap(),
                    y: y.parse::<i32>().unwrap(),
                }),
            });
        });

    offset_re
        .captures_iter(input)
        .map(|c| c.extract())
        .for_each(|(_, [a, x, y, b])| {
            let get_a_from_b_op = Operation::Offset(
                Pos {
                    x: x.parse::<i32>().unwrap(),
                    y: y.parse::<i32>().unwrap(),
                },
                b.to_string(),
            );
            let get_b_from_a_op = Operation::Offset(
                Pos {
                    x: -x.parse::<i32>().unwrap(),
                    y: -y.parse::<i32>().unwrap(),
                },
                a.to_string(),
            );

            adjlist.entry(b.to_string()).or_default().push(Edge {
                to: a.to_string(),
                operation: get_a_from_b_op,
            });
            adjlist.entry(a.to_string()).or_default().push(Edge {
                to: b.to_string(),
                operation: get_b_from_a_op,
            });
        });

    between_re
        .captures_iter(input)
        .map(|c| c.extract())
        .for_each(|(_, [midpoint, a, b])| {
            let midpoint_op = Operation::Between(a.to_string(), b.to_string());
            let midpoint_to_a = Operation::ReverseBetween(b.to_string(), midpoint.to_string());
            let midpoint_to_b = Operation::ReverseBetween(a.to_string(), midpoint.to_string());

            adjlist.entry(a.to_string()).or_default().extend(vec![
                Edge {
                    to: midpoint.to_string(),
                    operation: midpoint_op.clone(),
                },
                Edge {
                    to: b.to_string(),
                    operation: midpoint_to_b.clone(),
                },
            ]);
            adjlist.entry(b.to_string()).or_default().extend(vec![
                Edge {
                    to: midpoint.to_string(),
                    operation: midpoint_op,
                },
                Edge {
                    to: a.to_string(),
                    operation: midpoint_to_a.clone(),
                },
            ]);
            adjlist
                .entry(midpoint.to_string())
                .or_default()
                .extend(vec![
                    Edge {
                        to: a.to_string(),
                        operation: midpoint_to_a,
                    },
                    Edge {
                        to: b.to_string(),
                        operation: midpoint_to_b,
                    },
                ]);
        });

    let mut locations: HashMap<String, Pos> = HashMap::new();
    while let Some(Edge {
        to: visiting,
        operation: op,
    }) = bfs.pop_front()
    {
        locations.insert(
            visiting.clone(),
            match &op {
                Operation::AtPos(pos) => *pos,
                Operation::Offset(offset, from) => {
                    let from_pos = &locations[from];
                    Pos {
                        x: from_pos.x + offset.x,
                        y: from_pos.y + offset.y,
                    }
                }
                Operation::Between(btw1, btw2) => {
                    let pos1 = &locations[btw1];
                    let pos2 = &locations[btw2];

                    Pos {
                        x: (pos1.x + pos2.x) / 2,
                        y: (pos1.y + pos2.y) / 2,
                    }
                }
                Operation::ReverseBetween(other, midpoint) => {
                    let midpoint_pos = &locations[midpoint];
                    let other_pos = &locations[other];
                    Pos {
                        x: 2 * midpoint_pos.x - other_pos.x,
                        y: 2 * midpoint_pos.y - other_pos.y,
                    }
                }
            },
        );

        adjlist
            .get(&visiting)
            .unwrap_or(&Vec::default())
            .iter()
            .for_each(|neighbor| {
                if locations.contains_key(&neighbor.to) {
                    return;
                }

                // println!("{:?}", neighbor);
                let is_computable = match &neighbor.operation {
                    Operation::AtPos(_) => panic!("how?"),
                    Operation::Offset(_, from) => locations.contains_key(from),
                    Operation::Between(a, b) | Operation::ReverseBetween(a, b) => {
                        locations.contains_key(a) && locations.contains_key(b)
                    }
                };

                if is_computable {
                    bfs.push_back(neighbor.clone());
                }
            })
    }

    println!("{:?}", locations["SHOVEL"]);
}

fn main() {
    let input = stdin()
        .lines()
        .map(|l| l.unwrap())
        .collect::<Vec<_>>()
        .join("\n");

    part1(&input);
}
