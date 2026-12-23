use std::{
    collections::{HashMap, VecDeque},
    io::stdin,
    ops::{self, AddAssign, Neg},
};

use fraction::{Fraction, Zero};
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

fn part1(input: &str, solve_for: &str) {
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

    if let Some(pos) = locations.get(solve_for) {
        println!("{:?}", pos);
    } else {
        println!("could not find {}", solve_for);
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct FracPos {
    x: Fraction,
    y: Fraction,
}

impl ops::AddAssign for FracPos {
    fn add_assign(&mut self, rhs: FracPos) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl ops::Div<Fraction> for FracPos {
    type Output = FracPos;

    fn div(self, rhs: Fraction) -> Self::Output {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl ops::Mul<Fraction> for FracPos {
    type Output = FracPos;

    fn mul(self, rhs: Fraction) -> Self::Output {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

#[derive(Clone, Debug)]
struct Row {
    a: HashMap<String, Fraction>,
    b: FracPos,
}

fn part2(input: &str, solve_for: &str) {
    let exact_location_re = Regex::new(r"(.*) is at (\d+),(\d+)").unwrap();
    let offset_re = Regex::new(r"(.*) is ([+-]\d+),([+-]\d+) from (.*)").unwrap();
    let between_re = Regex::new(r"(.*) is between (.*) and (.*)").unwrap();

    let mut matrix = input
        .lines()
        .map(|line| {
            if let Some(capture) = exact_location_re.captures(line) {
                // x = n ==> x = n
                Row {
                    a: HashMap::from([(
                        capture.get(1).unwrap().as_str().to_string(),
                        Fraction::from(1),
                    )]),
                    b: FracPos {
                        x: Fraction::from(capture.get(2).unwrap().as_str().parse::<i32>().unwrap()),
                        y: Fraction::from(capture.get(3).unwrap().as_str().parse::<i32>().unwrap()),
                    },
                }
            } else if let Some(capture) = offset_re.captures(line) {
                // x = n + y ==> x - y = n
                Row {
                    a: HashMap::from([
                        (
                            capture.get(1).unwrap().as_str().to_string(),
                            Fraction::from(1),
                        ),
                        (
                            capture.get(4).unwrap().as_str().to_string(),
                            Fraction::from(-1),
                        ),
                    ]),
                    b: FracPos {
                        x: Fraction::from(capture.get(2).unwrap().as_str().parse::<i32>().unwrap()),
                        y: Fraction::from(capture.get(3).unwrap().as_str().parse::<i32>().unwrap()),
                    },
                }
            } else if let Some(capture) = between_re.captures(line) {
                // x = (y + z) / 2 ==> 2x - y - z = 0
                Row {
                    a: HashMap::from([
                        (
                            capture.get(1).unwrap().as_str().to_string(),
                            Fraction::from(2),
                        ),
                        (
                            capture.get(2).unwrap().as_str().to_string(),
                            Fraction::from(-1),
                        ),
                        (
                            capture.get(3).unwrap().as_str().to_string(),
                            Fraction::from(-1),
                        ),
                    ]),
                    b: FracPos {
                        x: Fraction::from(0),
                        y: Fraction::from(0),
                    },
                }
            } else {
                panic!("invalid input line");
            }
        })
        .collect::<Vec<_>>();

    // gives the row that has the solution to this variable
    let mut row_with_sol_for_var: HashMap<String, usize> = HashMap::new();

    // implements a basic row-reduced echelon solver
    // essentially, each iteration, we inspect the current row, and pick any column that
    // is non-zero. By picking that column, we hold the invariant: "this row MUST have the
    // solution to the column's respective variable"
    //
    // Every other row has this column zeroed out. It's now impossible for any other row
    // to have a non-zero value in this column. This is true because we do not pick the only
    // row with a non-zero value in this column ever again!
    //
    // Consequently, the algorithm just chooses columns to zero-out in arbitrary order, since
    // once zeroed, a row will stay zero
    for i in 0..(matrix.len()) {
        // pick a column in the current row that is non-zero. We want to then
        // make every other row in the column have a value of zero for this
        // variable
        let curr_row = matrix[i].clone();
        let col = curr_row.a.iter().find(|(_, val)| **val != Fraction::zero());
        if col.is_none() {
            continue;
        }

        let (zeroing_col_var_name, zeroing_col_val) = col.unwrap();
        row_with_sol_for_var.insert(zeroing_col_var_name.clone(), i);

        // now, we need to zero out the column across all the other rows
        matrix
            .iter_mut()
            .enumerate()
            .for_each(|(j, row_to_zero_out)| {
                if i == j {
                    return;
                }

                let other_row_col_val = row_to_zero_out.a.get(zeroing_col_var_name);
                if other_row_col_val.is_none() {
                    return;
                }

                let other_row_col_val = other_row_col_val.unwrap();

                let add_curr_row_by_factor = (other_row_col_val / zeroing_col_val).neg();

                // add each of the CURRENT row's columns to the other row's
                // columns, muliplied by the factor we need to zero out
                // current row's selected column
                curr_row.a.iter().for_each(|(curr_row_col, curr_row_val)| {
                    row_to_zero_out
                        .a
                        .entry(curr_row_col.clone())
                        .or_default()
                        .add_assign(add_curr_row_by_factor * *curr_row_val);
                });
                row_to_zero_out
                    .b
                    .add_assign(curr_row.b * add_curr_row_by_factor);
            })
    }

    if !row_with_sol_for_var.contains_key(solve_for) {
        println!("could not solve for {}", solve_for);
        return;
    }

    // the solver does not make sure every column has a "1" in it, only that
    // it is the only non-zero column. Thus, we need to look up the variable
    // and quickly solve for it
    let row_with_sol = &matrix[row_with_sol_for_var[solve_for]];
    let sol = row_with_sol.b / row_with_sol.a[solve_for];

    let x: f32 = sol.x.try_into().unwrap();
    let y: f32 = sol.y.try_into().unwrap();
    println!("{},{}", x, y);
}

fn main() {
    let input = stdin()
        .lines()
        .map(|l| l.unwrap())
        .collect::<Vec<_>>()
        .join("\n");

    part1(&input, "SHOVEL");
    part2(&input, "X");
}
