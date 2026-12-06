use std::collections::HashSet;

use aoc_2026::{dprintln, parse_input};
const DEBUG: bool = false;

fn cleanup_input(input: &str) -> Vec<String> {
    let parsed_input = parse_input(input);
    let parsed_input: Vec<String> = parsed_input[0]
        .split(" ")
        .map(|s| s.trim_prefix('[').trim_suffix(']').to_string())
        .collect();
    parsed_input
}

fn nums_and_ops(parsed_input: &Vec<String>) -> (Vec<&str>, Vec<&str>) {
    let mut num_vec: Vec<&str> = Vec::new();
    let mut ops_vec: Vec<&str> = Vec::new();

    for item in parsed_input {
        if item.parse::<f64>().is_ok() {
            num_vec.push(item);
        } else {
            ops_vec.push(item);
        }
    }

    (num_vec, ops_vec)
}

fn find_op(op: &str) -> String {
    match op {
        "bksp" => "bksp".to_string(),
        "oct" => "oct".to_string(),
        _ if op.contains('*') => "mult".to_string(),
        _ if op.contains('/') => "div".to_string(),
        _ if op.contains('>') => "switch".to_string(),
        _ => panic!("unknown operation: {op}"),
    }
}

fn handle_oct(input: u64) -> u64 {
    // convert input number to oct and return as normal dec
    let oct_str = format!("{:o}", input);
    oct_str.parse::<u64>().unwrap()
}

fn handle_switch(input: u64, op: &str) -> u64 {
    let (a, b) = op.split_once("->").unwrap();
    input.to_string().replace(a, b).parse::<u64>().unwrap()
}

fn handle_div(input: u64, op: &str) -> u64 {
    let div_num: u64 = op.trim_prefix('/').parse::<u64>().unwrap();
    input / div_num
}

fn handle_mult(input: u64, op: &str) -> u64 {
    let mult_num: u64 = op.trim_prefix('*').parse::<u64>().unwrap();
    input * mult_num
}

fn handle_bksp(input: u64) -> u64 {
    let input_str = input.to_string();
    if input_str.len() == 1 {
        return 0;
    }
    input_str[..input_str.len() - 1].parse::<u64>().unwrap()
}

fn do_op(input: u64, op: &str) -> u64 {
    let operation: String = find_op(op);
    let output: u64 = match operation.as_str() {
        "bksp" => handle_bksp(input),
        "oct" => handle_oct(input),
        "mult" => handle_mult(input, op),
        "div" => handle_div(input, op),
        "switch" => handle_switch(input, op),
        _ => panic!("unknown operation: {operation}"),
    };
    output
}

fn do_all_ops_p1(num_vec: Vec<&str>, op_vec: Vec<&str>) -> u64 {
    let mut gen_set: HashSet<u64> = HashSet::from([0]);
    let mut curr_vec: Vec<u64> = vec![0];

    for step in 0..3 {
        let mut next_vec: Vec<u64> = Vec::new();

        for &val in &curr_vec {
            // press a number button
            for num in &num_vec {
                // if val is 0, pressing the num button sets it to num
                // if val is not 0, pressing num button places the num to the right of val

                let next_val: u64 = if val == 0 {
                    num.parse::<u64>().unwrap()
                } else {
                    format!("{val}{num}").parse::<u64>().unwrap()
                };
                next_vec.push(next_val);
            }

            // press an op button
            for op in &op_vec {
                let next_val: u64 = do_op(val, op);
                next_vec.push(next_val);
            }
        }

        dprintln!("step {}: {next_vec:?}", step + 1);

        // add the new found values to set
        gen_set.extend(&next_vec);

        // update the current vector with next vector
        curr_vec = HashSet::<u64>::from_iter(next_vec).into_iter().collect();
    }

    gen_set.iter().sum()
}

fn do_all_ops_p2(num_vec: Vec<&str>, op_vec: Vec<&str>) -> u64 {
    let mut gen_set: HashSet<u64> = HashSet::from([0]);
    let mut curr_vec: Vec<u64> = vec![0];
    let mut step: u32 = 0;

    loop {
        if false {
            break;
        }
        step += 1;
        let mut next_vec: Vec<u64> = Vec::new();

        for &val in &curr_vec {
            // press a number button
            for num in &num_vec {
                // if val is 0, pressing the num button sets it to num
                // if val is not 0, pressing num button places the num to the right of val

                let next_val: u64 = if val == 0 {
                    num.parse::<u64>().unwrap()
                } else {
                    format!("{val}{num}").parse::<u64>().unwrap()
                };

                // here check if next_val is in gen_set or if its greater than 4 digits
                // if yes, continue, else push it to next_vec
                if gen_set.contains(&next_val) || next_val > 9999 {
                    continue;
                } else {
                    next_vec.push(next_val);
                }
            }

            // press an op button
            for op in &op_vec {
                let next_val: u64 = do_op(val, op);

                // here check if next_val is in gen_set or if its greater than 4 digits
                // if yes, continue, else push it to next_vec
                if gen_set.contains(&next_val) || next_val > 9999 {
                    continue;
                } else {
                    next_vec.push(next_val);
                }
            }
        }

        dprintln!("step {}: {next_vec:?}", step + 1);

        if next_vec.is_empty() {
            break;
        }

        // add the new found values to set
        gen_set.extend(&next_vec);

        // update the current vector with next vector
        curr_vec = HashSet::<u64>::from_iter(next_vec).into_iter().collect();
    }

    gen_set.iter().sum()
}

pub fn part_01(input: &str) -> usize {
    let parsed_input: Vec<String> = cleanup_input(input);
    dprintln!("parsed_input: {parsed_input:?}");

    let (nums, ops) = nums_and_ops(&parsed_input);
    dprintln!("nums: {nums:?}, ops: {ops:?}");

    do_all_ops_p1(nums, ops) as usize
}

pub fn part_02(input: &str) -> usize {
    let parsed_input: Vec<String> = cleanup_input(input);
    dprintln!("parsed_input: {parsed_input:?}");

    let (nums, ops) = nums_and_ops(&parsed_input);
    dprintln!("nums: {nums:?}, ops: {ops:?}");

    do_all_ops_p2(nums, ops) as usize
}
