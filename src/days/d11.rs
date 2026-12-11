use aoc_2026::*;
const DEBUG: bool = true;

fn find_id(value: i64, instruction_vec: Vec<&str>) -> i64 {
    let mut id: i64 = value;
    for instruction in instruction_vec {
        id = run_instruction(instruction, id);
    }
    id
}

fn run_instruction(instruction: &str, value: i64) -> i64 {
    let words: Vec<&str> = instruction.split_whitespace().collect();
    dprintln!("words: {words:?}");
    let conditional: bool = words.len() >= 9;
    let instruction_type: u8 = if words[2] == "acc" { 1 } else { 0 };
    let mut updated: i64 = value;

    if instruction_type == 1 {
        let change_str: &str = words[4];
        dprintln!("change_str: {change_str}");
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

pub fn part_01(input: &str) -> usize {
    let parsed_input: Vec<&str> = parse_input(input);
    dprintln!("parsed_input: {parsed_input:?}");

    let id: i64 = find_id(2026, parsed_input);
    dprintln!("id: {id}");

    0
}

pub fn part_02(input: &str) -> usize {
    0
}
