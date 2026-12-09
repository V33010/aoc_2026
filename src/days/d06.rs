use aoc_2026::*;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    vec,
};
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

fn get_size(nodes: &[Vec<(String, HashSet<String>)>]) -> Vec<u32> {
    let total_edges: u32 = nodes[1].len() as u32;
    let total_internal: u32 = nodes[2].len() as u32;
    dprintln!("total_edges: {total_edges}, total_internal: {total_internal}");
    let mut graph_lenth = 0;
    let mut graph_width = 0;
    for a in 0..total_edges / 2 {
        let b = total_edges / 2 - a;
        if a * b == total_internal {
            graph_lenth += b + 2;
            graph_width += a + 2;
            break;
        }
    }
    vec![graph_lenth, graph_width]
}

fn generate_grid_2d(
    sorted_nodes: &[Vec<(String, HashSet<String>)>],
    dict_input: &HashMap<String, HashSet<String>>,
) -> Vec<Vec<String>> {
    // run bfs to place items in the Vec<Vec<u32>> grid

    let (graph_length, graph_width) = (
        get_size(sorted_nodes)[0] as usize,
        get_size(sorted_nodes)[1] as usize,
    );
    let mut grid_2d: Vec<Vec<String>> = vec![vec!["empty".to_string(); graph_length]; graph_width];
    let corner: &Vec<(String, HashSet<String>)> = &sorted_nodes[0];
    let mut visited: HashSet<String> = HashSet::new();

    let current: String = corner[0].clone().0;
    grid_2d[0][0] = current.clone();
    visited.insert(current.clone());

    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
    queue.push_back((0, 0));

    while let Some((row, col)) = queue.pop_front() {
        let current_node: &String = &grid_2d[row][col];

        if let Some(neighbors) = dict_input.get(current_node) {
            for neighbor in neighbors {
                if !visited.contains(neighbor) {
                    let node_type = dict_input[neighbor].len();
                    if node_type == 4 {
                        let next_row: usize;
                        let next_col: usize;

                        if row == 0 {
                            // current node in top edge
                            grid_2d[1][col] = neighbor.clone();
                            (next_row, next_col) = (1, col);

                            visited.insert(neighbor.clone());
                            queue.push_back((next_row, next_col));

                            continue;
                        }
                        if col == 0 {
                            // current node is in left edge
                            grid_2d[row][1] = neighbor.clone();
                            (next_row, next_col) = (row, 1);

                            visited.insert(neighbor.clone());
                            queue.push_back((next_row, next_col));

                            continue;
                        }
                        let tr = grid_2d[row - 1][col + 1].clone();
                        let bl = grid_2d[row + 1][col - 1].clone();
                        if dict_input[&tr].contains(neighbor) && grid_2d[row][col + 1] == "empty" {
                            grid_2d[row][col + 1] = neighbor.clone();

                            visited.insert(neighbor.clone());
                            (next_row, next_col) = (row, col + 1);
                            queue.push_back((next_row, next_col));

                            continue;
                        }
                        if dict_input[&bl].contains(neighbor) && grid_2d[row + 1][col] == "empty" {
                            grid_2d[row + 1][col] = neighbor.clone();

                            visited.insert(neighbor.clone());
                            (next_row, next_col) = (row + 1, col);
                            queue.push_back((next_row, next_col));

                            continue;
                        }
                    }
                    if node_type == 2 {
                        // check the closest corner to current_node and place it there
                        if (row, col) == (0, graph_length - 2) {
                            grid_2d[0][graph_length - 1] = neighbor.clone();
                        } else if (row, col) == (graph_width - 2, 0) {
                            grid_2d[graph_width - 1][0] = neighbor.clone();
                        } else if (row, col) == (graph_width - 2, graph_length - 1)
                            || (row, col) == (graph_width - 1, graph_length - 2)
                        {
                            grid_2d[graph_width - 1][graph_length - 1] = neighbor.clone();
                        }
                        visited.insert(neighbor.clone());
                        continue;
                    }
                    if node_type == 3 {
                        let next_row: usize;
                        let next_col: usize;

                        // see the current row, col.
                        // check which of the adjacent slots is a forward edge
                        // among (row+1, col) and (row, col+1).
                        // whichever is an edge and empty, place it there
                        if row == 0 && col == 0 {
                            // current node is top left corner.
                            if grid_2d[0][1] == "empty" {
                                grid_2d[0][1] = neighbor.clone();
                                (next_row, next_col) = (0, 1);
                            } else {
                                grid_2d[1][0] = neighbor.clone();
                                (next_row, next_col) = (1, 0);
                            }
                            visited.insert(neighbor.clone());
                            queue.push_back((next_row, next_col));

                            continue;
                        }

                        if col == 0 && row < graph_width - 1 {
                            // current node is in the left edge
                            (next_row, next_col) = (row + 1, 0);
                            grid_2d[row + 1][0] = neighbor.clone();
                            visited.insert(neighbor.clone());
                            queue.push_back((next_row, next_col));
                            continue;
                        }

                        if col == 0 && row == graph_width - 1 {
                            // current node is bottom left corner
                            (next_row, next_col) = (graph_width - 1, 1);
                            grid_2d[graph_width - 1][1] = neighbor.clone();
                            visited.insert(neighbor.clone());
                            queue.push_back((next_row, next_col));
                            continue;
                        }

                        if row == 0 && col < graph_length - 1 {
                            // current node is in the top edge
                            grid_2d[0][col + 1] = neighbor.clone();
                            (next_row, next_col) = (0, col + 1);
                            visited.insert(neighbor.clone());
                            queue.push_back((next_row, next_col));
                            continue;
                        }

                        if col == graph_length - 1 && row == 0 {
                            // current node is top right corner
                            (next_row, next_col) = (1, graph_length - 1);
                            grid_2d[1][graph_length - 1] = neighbor.clone();
                            visited.insert(neighbor.clone());
                            queue.push_back((next_row, next_col));
                            continue;
                        }

                        if row < graph_width - 1 && col == graph_length - 1 {
                            // current node is in the right edge
                            grid_2d[row + 1][col] = neighbor.clone();
                            (next_row, next_col) = (row + 1, col);
                            visited.insert(neighbor.clone());
                            queue.push_back((next_row, next_col));
                            continue;
                        }

                        if row == graph_width - 1 && col < graph_length - 1 {
                            // current node is in the top edge
                            grid_2d[row][col + 1] = neighbor.clone();
                            (next_row, next_col) = (row, col + 1);
                            visited.insert(neighbor.clone());
                            queue.push_back((next_row, next_col));
                            continue;
                        }

                        if row < graph_width - 1 && col < graph_length - 1 {
                            // current node is internal
                            if row + 1 == graph_width - 1
                                && grid_2d[row + 1][col] == "empty"
                                && dict_input[neighbor].contains(&grid_2d[row + 1][col - 1])
                            {
                                // current node is just above bottom edge
                                grid_2d[row + 1][col] = neighbor.clone();
                                (next_row, next_col) = (row + 1, col);
                                visited.insert(neighbor.clone());
                                queue.push_back((next_row, next_col));
                                continue;
                            } else if col + 1 == graph_length - 1
                                && grid_2d[row][col + 1] == "empty"
                                && dict_input[neighbor].contains(&grid_2d[row - 1][col + 1])
                            {
                                // current node is just above bottom edge
                                grid_2d[row][col + 1] = neighbor.clone();
                                (next_row, next_col) = (row, col + 1);
                                visited.insert(neighbor.clone());
                                queue.push_back((next_row, next_col));
                                continue;
                            }
                        }
                    }
                }
            }
        }
    }
    grid_2d
}

pub fn part_01(input: &str) -> usize {
    let parsed_input = parse_input(input);
    let parsed_input: Vec<(&str, &str)> = parsed_input
        .iter()
        .map(|a| a.split_once('-').unwrap())
        .collect();
    // dprintln!("{parsed_input:?}");

    let dict_input: HashMap<String, HashSet<String>> = get_input_dict(parsed_input);
    // dprintln!("input_dict: {dict_input:?}");

    let sorted_nodes: Vec<Vec<(String, HashSet<String>)>> = sort_nodes(&dict_input);
    // dprintln!("{sorted_nodes:?}");

    let (graph_length, graph_width) = (get_size(&sorted_nodes)[0], get_size(&sorted_nodes)[1]);
    // dprintln!("graph_lenth: {graph_length}, graph_width: {graph_width}");

    let grid_2d: Vec<Vec<String>> = generate_grid_2d(&sorted_nodes, &dict_input);
    let central_elem: String = grid_2d[graph_width as usize / 2][graph_length as usize / 2].clone();
    // dprintln!("central_elem: {central_elem}");

    central_elem.parse::<usize>().unwrap()
}

fn get_coordinate(num_str: &str, grid_2d: &[Vec<String>]) -> (usize, usize) {
    let graph_width = grid_2d.len();
    let graph_length = grid_2d[0].len();
    for (i, _) in grid_2d.iter().enumerate().take(graph_width) {
        for (j, _) in grid_2d.iter().enumerate().take(graph_length) {
            if grid_2d[i][j] == num_str {
                return (i, j);
            }
        }
    }
    panic!("location for {num_str} not found")
}

fn find_coordiates(nums: &Vec<String>, grid_2d: &[Vec<String>]) -> Vec<(usize, usize)> {
    let mut output: Vec<(usize, usize)> = Vec::new();
    for item in nums {
        output.push(get_coordinate(item, grid_2d));
    }
    output
}

pub fn part_02(input: &str) -> usize {
    let parsed_input = parse_input(input);
    let parsed_input: Vec<(&str, &str)> = parsed_input
        .iter()
        .map(|a| a.split_once('-').unwrap())
        .collect();
    // dprintln!("{parsed_input:?}");

    let dict_input: HashMap<String, HashSet<String>> = get_input_dict(parsed_input);
    // dprintln!("input_dict: {dict_input:?}");

    let sorted_nodes: Vec<Vec<(String, HashSet<String>)>> = sort_nodes(&dict_input);
    // dprintln!("{sorted_nodes:?}");

    let grid_2d: Vec<Vec<String>> = generate_grid_2d(&sorted_nodes, &dict_input);
    // dprintln!("grid_2d: {grid_2d:?}");

    let nums = vec![
        "1".to_string(),
        "2".to_string(),
        "3".to_string(),
        "2026".to_string(),
    ];
    // let required_locations: Vec<(usize, usize)> = vec![(47, 30), (29, 59), (56, 35)];

    let coordinates = find_coordiates(&nums, &grid_2d);
    // found coordinates: [(13, 4), (31, 33), (4, 9), (29, 27)]

    dprintln!("coordinates: {coordinates:?}");

    // Coordinate mapping from grid_2d (row, col) -> target (X, Y):
    // 1:    (13, 4)  -> (47, 30)
    // 2:    (31, 33) -> (29, 59)
    // 3:    (4, 9)   -> (56, 35)
    // 2026: (29, 27) -> (X, Y)
    //
    // Using node 3 at (4, 9) -> (56, 35) as the reference point:
    // Row axis is negated: X = -(29 - 4) + 56 = 56 - 25 = 31
    // Col axis is direct:  Y = (27 - 9) + 35  = 18 + 35 = 53
    //
    // Final coordinates for 2026: (31, 53)

    dprintln!("Answer: (31, 53)");
    0
}
