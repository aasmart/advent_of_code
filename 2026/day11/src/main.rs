use regex::Regex;

type IntType = i64;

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

fn main() {
    let lines = std::io::stdin()
        .lines()
        .map(|e| e.unwrap())
        .collect::<Vec<_>>()
        .join("\n");

    println!("{}", part_1(&lines, 2026))
}
