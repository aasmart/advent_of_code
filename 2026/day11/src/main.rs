use std::collections::BTreeSet;

use regex::Regex;

type IntType = i64;

#[derive(Debug)]
enum Predicate {
    Lt(IntType),
    Gt(IntType),
}

impl Predicate {
    fn evalaute(&self, acc: IntType) -> bool {
        match *self {
            Predicate::Lt(v) => acc < v,
            Predicate::Gt(v) => acc > v,
        }
    }
}

#[derive(Debug)]
enum Instruction {
    Add(IntType),
    Sub(IntType),
    Predicated(Box<Instruction>, Predicate),
}

impl Instruction {
    fn evalaute(&self, acc: IntType) -> IntType {
        match self {
            Instruction::Add(v) => acc + v,
            Instruction::Sub(v) => v - acc,
            Instruction::Predicated(instr, pred) => {
                if pred.evalaute(acc) {
                    instr.evalaute(acc)
                } else {
                    acc
                }
            }
        }
    }
}

fn part_1(input: &str, target: IntType) -> IntType {
    let instruction_re = Regex::new(r"^acc = (\S+) (\+|-) (\S*)(?: if acc (<|>) (\S+))?$").unwrap();
    input
        .lines()
        .map(|line| {
            let capture = instruction_re.captures(line).unwrap();

            let instruction = if capture.get(2).unwrap().as_str() == "+" {
                Instruction::Add(capture.get(3).unwrap().as_str().parse::<IntType>().unwrap())
            } else {
                Instruction::Sub(capture.get(1).unwrap().as_str().parse::<IntType>().unwrap())
            };

            if let Some(predicate) = capture.get(4) {
                let pred_val = capture.get(5).unwrap().as_str().parse::<IntType>().unwrap();
                let pred = match predicate.as_str() {
                    "<" => Predicate::Lt(pred_val),
                    ">" => Predicate::Gt(pred_val),
                    _ => panic!("unknown pred"),
                };
                Instruction::Predicated(Box::new(instruction), pred)
            } else {
                instruction
            }
        })
        .fold(target, |acc, instruction| instruction.evalaute(acc))
}

#[derive(PartialEq, PartialOrd, Eq, Ord, Clone, Debug)]
struct Interval {
    lower: IntType,
    upper: IntType,
}

impl Interval {
    fn unit(n: IntType) -> Self {
        Self { lower: n, upper: n }
    }

    fn can_merge(&self, other: &Interval) -> bool {
        (self.upper >= other.lower && self.lower <= other.lower)
            || (other.upper >= self.lower && other.lower <= self.lower)
            || (self.upper + 1 == other.lower)
            || (other.upper + 1 == self.lower)
    }

    fn merge(&self, other: &Interval) -> Self {
        assert!(self.can_merge(other));
        Self {
            lower: self.lower.min(other.lower),
            upper: self.upper.max(other.upper),
        }
    }

    fn contains(&self, n: IntType) -> bool {
        self.lower <= n && n <= self.upper
    }

    fn size(&self) -> usize {
        (self.upper - self.lower + 1) as usize
    }

    fn add(&self, n: IntType) -> Self {
        Self {
            lower: self.lower + n,
            upper: self.upper + n,
        }
    }

    fn subtract_from(&self, n: IntType) -> Self {
        let a = n - self.lower;
        let b = n - self.upper;

        Self {
            lower: a.min(b),
            upper: a.max(b),
        }
    }

    /*
     * Splits the set into two based on a predicate
     *
     * If it exists, the first element of the tuple will be the interval
     * that satisfies the predicate.
     */
    fn split(&self, predicate: &Predicate) -> (Option<Self>, Option<Self>) {
        match *predicate {
            Predicate::Lt(n) => {
                if n <= self.lower {
                    (None, Some(self.clone()))
                } else if n > self.upper {
                    (Some(self.clone()), None)
                } else {
                    (
                        Some(Self {
                            lower: self.lower,
                            upper: n - 1,
                        }),
                        Some(Self {
                            lower: n,
                            upper: self.upper,
                        }),
                    )
                }
            }
            Predicate::Gt(n) => {
                if n >= self.upper {
                    (None, Some(self.clone()))
                } else if n < self.lower {
                    (Some(self.clone()), None)
                } else {
                    (
                        Some(Self {
                            lower: n + 1,
                            upper: self.upper,
                        }),
                        Some(Self {
                            lower: self.lower,
                            upper: n,
                        }),
                    )
                }
            }
        }
    }
}

// me when I use a logn data structure, but do an O(n) insert
fn interval_set_insert(set: &mut BTreeSet<Interval>, interval: Interval) {
    let to_merge: Vec<_> = set.extract_if(.., |int| int.can_merge(&interval)).collect();
    let merged_interval = to_merge
        .iter()
        .fold(interval, |acc, curr_interval| acc.merge(curr_interval));
    set.insert(merged_interval);
}

fn part_2(input: &str, target: IntType) -> usize {
    let instruction_re = Regex::new(r"^acc = (\S+) (\+|-) (\S*)(?: if acc (<|>) (\S+))?$").unwrap();
    let mut intervals: BTreeSet<Interval> = BTreeSet::new();
    intervals.insert(Interval::unit(target));

    input
        .lines()
        .map(|line| {
            let capture = instruction_re.captures(line).unwrap();

            let instruction = if capture.get(2).unwrap().as_str() == "+" {
                Instruction::Add(capture.get(3).unwrap().as_str().parse::<IntType>().unwrap())
            } else {
                Instruction::Sub(capture.get(1).unwrap().as_str().parse::<IntType>().unwrap())
            };

            if let Some(predicate) = capture.get(4) {
                let pred_val = capture.get(5).unwrap().as_str().parse::<IntType>().unwrap();
                let pred = match predicate.as_str() {
                    "<" => Predicate::Lt(pred_val),
                    ">" => Predicate::Gt(pred_val),
                    _ => panic!("unknown pred"),
                };
                Instruction::Predicated(Box::new(instruction), pred)
            } else {
                instruction
            }
        })
        .rev()
        .fold(intervals, |acc, instr| {
            println!("{:?}", instr);
            println!("{:?}", acc.len());
            let mut next_set: BTreeSet<Interval> = BTreeSet::new();
            acc.iter()
                .flat_map(|target_interval| match &instr {
                    Instruction::Add(n) => vec![target_interval.add(-n)],
                    Instruction::Sub(n) => vec![target_interval.subtract_from(*n)],
                    Instruction::Predicated(instruction, predicate) => {
                        // if the current value does not satisfy the predict, then it can pass
                        // through unchanged
                        //
                        // if it does satisfy, then it should not be included
                        // we can then solve for if any value equals this target though, and include it
                        // if it satisfies the predicate
                        let transformed_interval = match **instruction {
                            Instruction::Add(n) => target_interval.add(-n),
                            Instruction::Sub(n) => target_interval.subtract_from(n),
                            Instruction::Predicated(_, _) => panic!(),
                        };

                        // the piece of the interval that will not be mapped by the instruction
                        // since it does not satisfy the predicate. Thus, the values in the interval
                        // can pass through it unchanged
                        let non_transformed_interval = target_interval.split(predicate).1;

                        // part of the original interval that can be transformed into our target interval
                        // after this instruction because it satisfies the predicate
                        let valid_transform_interval = transformed_interval.split(predicate).0;

                        let res: Vec<Interval> =
                            match (non_transformed_interval, valid_transform_interval) {
                                (Some(int_a), Some(int_b)) => {
                                    if int_a.can_merge(&int_b) {
                                        vec![int_a.merge(&int_b)]
                                    } else {
                                        vec![int_a, int_b]
                                    }
                                }
                                (Some(int), _) | (_, Some(int)) => vec![int],
                                (None, None) => vec![],
                            };
                        res
                    }
                })
                .for_each(|int| {
                    interval_set_insert(&mut next_set, int);
                });

            next_set
        })
        .iter()
        .map(|int| int.size())
        .sum()
}

fn main() {
    let lines = std::io::stdin()
        .lines()
        .map(|e| e.unwrap())
        .collect::<Vec<_>>()
        .join("\n");

    println!("{}", part_1(&lines, 2026));
    println!("{}", part_2(&lines, 2026))
}
