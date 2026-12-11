use aoc_2026::*;
const DEBUG: bool = true;

fn find_id(value: i64, instruction_vec: &Vec<&str>) -> i64 {
    let mut id: i64 = value;
    for instruction in instruction_vec {
        id = run_instruction(instruction, id);
    }
    id
}

fn run_instruction(instruction: &str, value: i64) -> i64 {
    let words: Vec<&str> = instruction.split_whitespace().collect();
    // dprintln!("words: {words:?}");
    let conditional: bool = words.len() >= 9;
    let instruction_type: u8 = if words[2] == "acc" { 1 } else { 2 };
    let mut updated: i64 = value;

    if instruction_type == 1 {
        let change_str: &str = words[4];
        // dprintln!("change_str: {change_str}");
        let change: i64 = change_str.parse().unwrap();
        updated += change;
    } else {
        let change: i64 = words[2].parse().unwrap();
        updated = change - updated;
    }

    if conditional {
        let inequality: &str = words[words.len() - 2];
        let compared_to: i64 = words[words.len() - 1].parse().unwrap();

        let satisfy: bool = if inequality == ">" {
            value > compared_to
        } else {
            value < compared_to
        };
        if satisfy { updated } else { value }
    } else {
        updated
    }
}

fn run_instruction_reverse(instruction: &Instruction, interval: (i64, i64)) -> Vec<(i64, i64)> {
    let mut output_vec: Vec<(i64, i64)> = Vec::new();

    match instruction.cond {
        None => match instruction.op {
            Op::Add(change) => {
                output_vec.push((interval.0 - change, interval.1 - change));
                return output_vec;
            }
            Op::SubFrom(change) => {
                output_vec.push((change - interval.1, change - interval.0));
                return output_vec;
            }
        },
        Some(condition) => {
            let previous_value_left: i64 = match instruction.op {
                Op::Add(change) => interval.0 - change,
                Op::SubFrom(change) => change - interval.1,
            };
            let previous_value_right: i64 = match instruction.op {
                Op::Add(change) => interval.1 - change,
                Op::SubFrom(change) => change - interval.0,
            };
            match condition {
                Cond::Gt(compared_to) => {
                    if previous_value_right > compared_to && previous_value_left > compared_to {
                        output_vec.push((previous_value_left, previous_value_right));
                    } else if previous_value_right > compared_to
                        && previous_value_left <= compared_to
                    {
                        output_vec.push((compared_to + 1, previous_value_right));
                    };

                    if interval.0 <= compared_to && interval.1 <= compared_to {
                        output_vec.push((interval.0, interval.1));
                    } else if interval.0 <= compared_to && interval.1 > compared_to {
                        output_vec.push((interval.0, compared_to));
                    }
                }
                Cond::Lt(compared_to) => {
                    if previous_value_right < compared_to && previous_value_left < compared_to {
                        output_vec.push((previous_value_left, previous_value_right));
                    } else if previous_value_left < compared_to
                        && previous_value_right >= compared_to
                    {
                        output_vec.push((previous_value_left, compared_to - 1));
                    };

                    if interval.0 >= compared_to && interval.1 >= compared_to {
                        output_vec.push((interval.0, interval.1));
                    } else if interval.0 < compared_to && interval.1 >= compared_to {
                        output_vec.push((compared_to, interval.1));
                    }
                }
            }
        }
    }

    output_vec
}

#[derive(Clone, Copy)]
enum Op {
    Add(i64),
    SubFrom(i64),
}

#[derive(Clone, Copy)]
enum Cond {
    Gt(i64),
    Lt(i64),
}

#[derive(Clone, Copy)]
struct Instruction {
    op: Op,
    cond: Option<Cond>,
}

fn parse_instruction(instruction: &str) -> Instruction {
    let words: Vec<&str> = instruction.split_whitespace().collect();
    let first = words[2];
    let conditional: bool = words.len() > 5;

    let mut condition: Option<Cond> = None;

    let operation: Op = if first == "acc" {
        let value = words[4].parse::<i64>().unwrap();
        Op::Add(value)
    } else {
        let value = words[2].parse::<i64>().unwrap();
        Op::SubFrom(value)
    };
    if conditional {
        let value = words[words.len() - 1].parse::<i64>().unwrap();
        let inequality = words[words.len() - 2];
        if inequality == ">" {
            condition = Some(Cond::Gt(value));
        } else {
            condition = Some(Cond::Lt(value));
        }
    }

    let parsed_instruction: Instruction = Instruction {
        op: operation,
        cond: condition,
    };

    parsed_instruction
}

fn merge_intervals(mut input: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    input.sort_unstable();
    let mut output: Vec<(i64, i64)> = Vec::new();
    for (left, right) in input {
        if output.last_mut().is_none() {
            output.push((left, right));
            continue;
        }

        let previous = output.last_mut().unwrap();
        if left <= previous.1 + 1 {
            previous.1 = previous.1.max(right);
            continue;
        } else if left > previous.1 + 1 {
            output.push((left, right));
            continue;
        }
    }
    output
}

fn count_items_from_interval(input: Vec<(i64, i64)>) -> usize {
    let mut count: i64 = 0;
    for interval in input {
        let temp: i64 = interval.1 - interval.0 + 1;
        count += temp;
    }
    count as usize
}

fn find_count(instruction_vec: &Vec<&str>, value: i64) -> usize {
    let mut backtrack_vec: Vec<(i64, i64)> = vec![(value, value)];
    let mut parsed_instructions: Vec<Instruction> = Vec::new();
    for instruction in instruction_vec {
        parsed_instructions.push(parse_instruction(instruction));
    }
    let total_steps = parsed_instructions.len();
    let mut step = 0;
    for instruction in parsed_instructions.iter().rev() {
        dprintln!();
        step += 1;
        dprintln!("Step: {step}/{total_steps}");

        let mut temp_vec: Vec<(i64, i64)> = Vec::new();
        for interval in &backtrack_vec {
            let inner_vec: Vec<(i64, i64)> = run_instruction_reverse(instruction, *interval);
            temp_vec.extend(inner_vec.iter());
        }
        let temp_vec_len: usize = temp_vec.len();
        dprintln!("temp_vec_len: {temp_vec_len}");
        backtrack_vec = merge_intervals(temp_vec);
    }

    count_items_from_interval(backtrack_vec)
}

pub fn part_01(input: &str) -> usize {
    let parsed_input: Vec<&str> = parse_input(input);
    dprintln!("parsed_input: {parsed_input:?}");

    let id: i64 = find_id(2026, &parsed_input);

    println!("id: {id}");

    0
}

pub fn part_02(input: &str) -> usize {
    let parsed_input: Vec<&str> = parse_input(input);
    dprintln!("parsed_input: {parsed_input:?}");

    let required_value: i64 = 2026;
    let count = find_count(&parsed_input, required_value);
    println!("count: {count}");

    0
}
