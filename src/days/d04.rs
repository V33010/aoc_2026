use aoc_2026::{dprintln, parse_input};
const DEBUG: bool = false;

// colors: red (r), orange (o), yellow (y), green (g), blue (b), and violet (v)

pub fn part_01(input: &str) -> usize {
    let parsed_input = parse_input(input);
    dprintln!("parsed_input: {parsed_input:?}");

    let total_cost = find_total_cost(parsed_input);
    dprintln!("total cost: {total_cost}");
    total_cost
}

fn all_wildcard(input: &str) -> bool {
    let mut output: bool = true;
    for c in input.chars() {
        if c != '?' {
            output = false;
            break;
        }
    }
    output
}

fn find_period(input: &str) -> usize {
    // for period in 1..=input.len() check each period
    // if pass -> return period
    // if false -> continue
    //
    for period in 1..=input.len() {
        if check_period(input, period) {
            return period;
        } else {
            continue;
        }
    }

    input.len()
}

fn check_period(input: &str, period: usize) -> bool {
    let input: Vec<char> = input.chars().collect();
    let mut memory: Vec<char> = vec!['?'; period];

    for (i, memory_char_reference) in memory.iter_mut().enumerate() {
        let mut test_idx = i;
        while test_idx < input.len() {
            let test_char = input[test_idx];

            test_idx += period;

            if test_char == '?' {
                continue;
            } else {
                if *memory_char_reference == '?' {
                    *memory_char_reference = test_char;
                } else {
                    if *memory_char_reference == test_char {
                        continue;
                    } else {
                        return false;
                    }
                }
            }
        }
    }
    true
}

fn find_total_cost(all_strings: Vec<&str>) -> usize {
    let mut total_cost: usize = 0;
    for item in all_strings {
        total_cost += find_string_cost(item);
    }
    total_cost
}

fn find_string_cost(input: &str) -> usize {
    let trimmed_input = input.trim_matches('?');
    let cost: usize = if all_wildcard(input) || trimmed_input.len() == 1 {
        1
    } else {
        find_period(trimmed_input)
    };

    dprintln!("cost of {input} is {cost}");
    cost
}

fn reconstruct_string(input: Vec<&str>) -> String {
    let mut output: String = String::new();
    for item in input.iter() {
        output.push_str(item);
    }
    output
}

pub fn part_02(input: &str) -> usize {
    let parsed_input = parse_input(input);
    dprintln!("parsed_input: {parsed_input:?}");

    let reconstructed_string: String = reconstruct_string(parsed_input);
    dprintln!("reconstructed_string: {reconstructed_string}");

    let cost = find_period(&reconstructed_string);
    dprintln!("cost: {cost}");
    cost
}
