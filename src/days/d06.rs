use aoc_2026::*;
use std::collections::{HashMap, HashSet};
const DEBUG: bool = true;

fn get_input_dict(parsed_input: Vec<(&str, &str)>) -> HashMap<String, HashSet<String>> {
    let mut output: HashMap<String, HashSet<String>> = HashMap::new();
    for (node, nodes_str) in parsed_input.clone() {
        let node_vec: Vec<String> = nodes_str.split(',').map(|a| a.to_string()).collect();
        output.entry(node.to_string()).or_default().extend(node_vec);
    }

    for (node, nodes_str) in parsed_input {
        let node_vec: Vec<String> = nodes_str.split(',').map(|a| a.to_string()).collect();
        for item in node_vec {
            output
                .entry(item.to_string())
                .or_default()
                .extend(vec![node.to_string()]);
        }
    }
    output
}

fn sort_nodes(
    dict_input: &HashMap<String, HashSet<String>>,
) -> Vec<Vec<(String, HashSet<String>)>> {
    let mut corner: Vec<(String, HashSet<String>)> = Vec::new();
    let mut edge: Vec<(String, HashSet<String>)> = Vec::new();
    let mut internal: Vec<(String, HashSet<String>)> = Vec::new();
    for (key, value_set) in dict_input {
        if value_set.len() == 2 {
            corner.push((key.to_string(), value_set.clone()));
        } else if value_set.len() == 3 {
            edge.push((key.to_string(), value_set.clone()));
        } else if value_set.len() == 4 {
            internal.push((key.to_string(), value_set.clone()));
        } else {
            panic!("{value_set:?} size incompatible");
        }
    }

    vec![corner, edge, internal]
    // todo!()
}

fn get_size(nodes: &Vec<Vec<(String, HashSet<String>)>>) -> Vec<u32> {
    let total_edges: u32 = nodes[1].len() as u32;
    let total_internal: u32 = nodes[2].len() as u32;
    dprintln!("total_edges: {total_edges}, total_internal: {total_internal}");
    let mut graph_lenth = 0 as u32;
    let mut graph_width = 0 as u32;
    for a in 0..total_edges / 2 {
        let b = total_edges / 2 - a;
        if a * b == total_internal {
            graph_lenth += b + 2;
            graph_width += a + 2;
        }
    }
    vec![graph_lenth, graph_width]
}

pub fn part_01(input: &str) -> usize {
    let parsed_input = parse_input(input);
    let parsed_input: Vec<(&str, &str)> = parsed_input
        .iter()
        .map(|a| a.split_once('-').unwrap())
        .collect();
    dprintln!("{parsed_input:?}");
    let dict_input: HashMap<String, HashSet<String>> = get_input_dict(parsed_input);
    dprintln!("input_dict: {dict_input:?}");
    let sorted_nodes = sort_nodes(&dict_input);
    dprintln!("{sorted_nodes:?}");
    let (graph_length, graph_width) = (
        get_size(&sorted_nodes)[0] as u32,
        get_size(&sorted_nodes)[1] as u32,
    );
    dprintln!("graph_lenth: {graph_length}, graph_width: {graph_width}");

    0
}

pub fn part_02(input: &str) -> usize {
    let parsed_input = parse_input(input);
    // dprintln!("{parsed_input:?}");

    0
}
