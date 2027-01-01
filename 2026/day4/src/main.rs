// for a pattern to repeat, every character at pos x + num_instrs * num_times_to_repeat must be
// equal, or be '?'
// thus, this works by starting at 1 instruction, and increasing until every character satisfies
// this property
fn part_1(input: &[String]) -> usize {
    input.iter().fold(0, |acc, barcode| {
        (1..=barcode.len())
            .find(|num_instrs| {
                barcode.char_indices().all(|(idx, curr_char)| {
                    barcode
                        .chars()
                        .skip(idx)
                        .step_by(*num_instrs)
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
                })
            })
            .unwrap()
            + acc
    })
}

fn part_1_alternate(input: &[Vec<char>]) {
    let num_instrs = input.iter().fold(0, |acc, barcode| {
        acc + (1..=barcode.len()).fold(0, |acc, num_instrs| {
            let valid = !barcode
                .chunks(num_instrs)
                .fold(vec!['?'; num_instrs], |acc, chunk| {
                    let res = chunk
                        .iter()
                        .zip(acc.iter())
                        .map(|(a, b)| {
                            if *a != *b && *a != '?' && *b != '?' {
                                'x'
                            } else if *a == '?' {
                                *b
                            } else {
                                *a
                            }
                        })
                        .collect::<Vec<_>>();

                    if res.contains(&'x') { vec!['x'] } else { res }
                })
                .contains(&'x');

            if valid && acc == 0 { num_instrs } else { acc }
        })
    });

    println!("part 1: {}", num_instrs);
}

fn main() {
    let input: Vec<_> = std::io::stdin().lines().map(|s| s.unwrap()).collect();

    println!("part 1: {}", part_1(&input));

    let single_barcode = vec![input.clone().join("")];
    println!("part 2: {}", part_1(&single_barcode));
}
