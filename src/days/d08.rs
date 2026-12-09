use aoc_2026::*;
// const DEBUG: bool = true;
const DEBUG: bool = false;

fn get_initials(input: &str) -> (Vec<char>, usize, usize) {
    let parsed_input: Vec<&str> = parse_input(input);
    // parsed_input: ["Seed: njdpgsrw", "Password start: 1342", "Password length: 16"]

    let parsed_input = parsed_input
        .iter()
        .map(|a| a.split_once(": ").unwrap().1)
        .collect::<Vec<&str>>();

    dprintln!("parsed_input: {parsed_input:?}");
    let seed: Vec<char> = parsed_input[0].chars().collect();

    let start: usize = parsed_input[1].parse().unwrap();
    let length: usize = parsed_input[2].parse().unwrap();

    (seed, start, length)
}

fn length_at_step(seed: &[char], step: usize) -> usize {
    let mut current_length: usize = seed.len();
    for i in 1..=step {
        let new_length: usize = current_length + i;
        current_length = new_length
    }
    current_length
}

fn length_at_next_step(current_length: usize, step: usize) -> usize {
    current_length + step
}

fn find_step_for_index(seed: &[char], required_index: usize) -> usize {
    dprintln!("finding step for index: {required_index}");
    let mut step = 0;
    let mut current_length = seed.len();
    loop {
        step += 1;
        // dprintln!("current step: {step}");
        let next_length = length_at_next_step(current_length, step);
        // dprintln!("current_length: {current_length}");
        // dprintln!("required_lengt: {required_index}");
        if next_length > required_index {
            return step;
        }
        current_length = next_length;
    }
}

fn find_previous_index(seed: &[char], test_index: usize) -> usize {
    dprintln!("searching previous index...");
    let step: usize = find_step_for_index(seed, test_index);
    dprintln!("step found: {step}");
    let previous_length = length_at_step(seed, step - 1);
    let sub_string_index = test_index - previous_length;

    let output_index = 2 * step - 2 - sub_string_index;
    dprintln!("previous_index: {output_index}");
    output_index
}

fn find_base_index(seed: &[char], test_index: usize) -> usize {
    let mut updated_index: usize = test_index;

    while updated_index >= seed.len() {
        updated_index = find_previous_index(seed, updated_index);
    }

    updated_index
}

fn find_string_by_backtracking(seed: &[char], start: usize, length: usize) -> String {
    let mut chars_vec: Vec<&char> = Vec::new();
    for index in start - 1..start - 1 + length {
        dprintln!("finding base index for current index: {index}");
        let base_index: usize = find_base_index(seed, index);
        chars_vec.push(&seed[base_index]);
    }

    let output_string: String = chars_vec.iter().map(|c| **c).collect();

    output_string
}

fn _extension(seed: Vec<char>, start: usize, length: usize) -> Vec<char> {
    let mut step: usize = 1;
    let mut current_char_vec = seed;
    let mut start_pointer: usize = 0;
    while start_pointer < start {
        // todo!();
        let end_pointer = start_pointer + step;
        let current_len = current_char_vec.len();

        println!("step: {step}");
        println!("current_len: {current_len}");
        dprintln!("start_pointer: {start_pointer}");
        dprintln!("end_pointer: {end_pointer}");

        current_char_vec.extend_from_within(start_pointer..end_pointer);
        current_char_vec[current_len..].reverse();

        if current_char_vec.len() > (start + length) {
            let required_slice = &current_char_vec[start - 1..start + length - 1];
            dprintln!("required_slice: {required_slice:?}");
            return required_slice.to_vec();
        }

        dprintln!("current_char_vec: {current_char_vec:?}");
        println!();

        start_pointer += 1;
        step += 1;
    }
    todo!()
}

pub fn part_01(input: &str) -> usize {
    let (seed, start, length) = get_initials(input);
    dprintln!("seed: {seed:?}, start: {start}, length: {length}");

    // let required_string: String = extension(seed.clone(), start, length).iter().collect();
    let required_string: String = find_string_by_backtracking(&seed, start, length);
    println!("required_string: {required_string}");
    0
}

pub fn part_02(input: &str) -> usize {
    let (seed, mut start, length) = get_initials(input);
    start += 100000000000000;
    dprintln!("seed: {seed:?}, start: {start}, length: {length}");

    // let required_string: String = extension(seed.clone(), start, length).iter().collect();
    let required_string: String = find_string_by_backtracking(&seed, start, length);
    println!("required_string: {required_string}");
    0
}
