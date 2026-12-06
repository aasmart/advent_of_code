// for a pattern to repeat, every character at pos x + num_instrs * num_times_to_repeat must be
// equal, or be '?'
// thus, this works by starting at 1 instruction, and increasing until every character satisfies
// this property
fn part_1(input: &[String]) {
    let num_instrs = input.iter().fold(0, |acc, barcode| {
        acc + (1..=barcode.len()).fold(0, |acc, num_instrs| {
            let valid = barcode
                .char_indices()
                .fold(true, |valid, (idx, curr_char)| {
                    valid
                        && barcode
                            .chars()
                            .skip(idx)
                            .step_by(num_instrs)
                            .fold((curr_char, true), |(prev_char, valid), curr_char| {
                                if prev_char == curr_char || prev_char == '?' || curr_char == '?' {
                                    if curr_char != '?' {
                                        (curr_char, valid && true)
                                    } else {
                                        (prev_char, valid && true)
                                    }
                                } else {
                                    (curr_char, false)
                                }
                            })
                            .1
                });

            if valid && acc == 0 {
                println!("{}", num_instrs);
                num_instrs
            } else {
                acc
            }
        })
    });

    println!("part 1: {}", num_instrs);
}

fn part_1_alternate(input: &[String]) {
    let num_instrs = input.iter().fold(0, |acc, barcode| {
        acc + (1..=barcode.len()).fold(0, |acc, num_instrs| {
            let valid = barcode
                .char_indices()
                .fold(true, |valid, (idx, curr_char)| {
                    valid
                        && barcode
                            .chars()
                            .skip(idx)
                            .step_by(num_instrs)
                            .fold((curr_char, true), |(prev_char, valid), curr_char| {
                                if prev_char == curr_char || prev_char == '?' || curr_char == '?' {
                                    if curr_char != '?' {
                                        (curr_char, valid && true)
                                    } else {
                                        (prev_char, valid && true)
                                    }
                                } else {
                                    (curr_char, false)
                                }
                            })
                            .1
                });

            if valid && acc == 0 {
                println!("{}", num_instrs);
                num_instrs
            } else {
                acc
            }
        })
    });

    println!("part 1: {}", num_instrs);
}

fn main() {
    let input: Vec<_> = std::io::stdin().lines().map(|s| s.unwrap()).collect();

    part_1(&input);

    // TODO: slow because I don't early return
    let single_barcode = vec![input.clone().join("")];
    part_1(&single_barcode);
}
