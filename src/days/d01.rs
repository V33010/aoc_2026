use aoc_2026::parse_input;
use std::collections::HashMap;
// use aoc_2026::*;

pub fn part_01(input: &str) -> usize {
    let parsed_input = parse_input(input);
    let mut item_dict: HashMap<usize, usize> = HashMap::new();
    for item in parsed_input {
        // println!("{item}");
        let num: usize = item
            .trim()
            .parse::<usize>()
            .expect("error converting to usize");
        // println!("{num}");
        *item_dict.entry(num).or_insert(0) += 1;
    }
    // println!("{item_dict:?}");

    let mut entries: Vec<(usize, usize)> = item_dict.into_iter().collect();
    // println!("{entries:?}");
    entries.sort_by_key(|a| std::cmp::Reverse(a.1));
    // println!("{entries:?}");

    let required_slice = &entries[..3];

    let mut output = 1;
    for term in required_slice {
        output *= term.0;
    }
    output
}

pub fn part_02(input: &str) -> usize {
    let parsed_input = parse_input(input);
    let mut item_dict: HashMap<usize, usize> = HashMap::new();
    for item in parsed_input {
        // println!("{item}");
        let num: usize = item
            .trim()
            .parse::<usize>()
            .expect("error converting to usize");
        // println!("{num}");
        *item_dict.entry(num).or_insert(0) += 1;
    }
    // println!("{item_dict:?}");

    let mut entries: Vec<(usize, usize)> = item_dict.into_iter().collect();
    // println!("{entries:?}");
    entries.sort_by_key(|a| a.1);
    // println!("{entries:?}");

    let required_slice = &entries[..3];

    let mut output = 1;
    for term in required_slice {
        output *= term.0;
    }
    output
}
