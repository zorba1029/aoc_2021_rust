// advent/day_18.rs - part 1 and part 2
#[allow(unused_imports)]
use log::{debug, info};
#[allow(unused_imports)]
use std::cell::RefCell;
use std::fs::File;
use std::io::{BufRead, BufReader};
#[allow(unused_imports)]
use std::rc::Rc;
#[allow(unused_imports)]
use std::str::Chars;

// use crate::advent::day18::tokenizer::Token;
use super::tokenizer::{tokenize, Token};
use super::tree_handler::{clone_tree, parse_tokens, tree_to_list, TreeNode, TreeNodePtr};

fn handle_input(filename: &str) -> (Vec<String>, Vec<Vec<Token>>, Vec<Option<TreeNodePtr>>) {
    let file = File::open(filename).expect("Couldn't open input file.");
    let buf = BufReader::new(file);
    let input_lines = buf
        .lines()
        .map(|line| line.unwrap())
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<String>>();

    let tokens_matrix = input_lines.iter().map(|line| tokenize(line)).collect::<Vec<Vec<Token>>>();

    let tree_list = tokens_matrix
        .iter()
        .map(|tokens| parse_tokens(tokens, &mut 0))
        .collect::<Vec<Option<TreeNodePtr>>>();

    info!("Input Tree list length: {} trees", tree_list.len());

    for (index, line) in input_lines.iter().enumerate() {
        debug!("[{}] input_lines : {:#?}", index, line);
    }

    (input_lines, tokens_matrix, tree_list)
}

#[allow(dead_code)]
fn print_tree(node: &TreeNode, depth: usize) {
    let indent = "  ".repeat(depth);

    if let Some(value) = node.value {
        debug!("{}Leaf: {}", indent, value);
    } else {
        debug!("{}Non-Leaf:", indent);
        if let Some(ref left) = node.left_child {
            print_tree(&left.borrow(), depth + 1);
        }
        if let Some(ref right) = node.right_child {
            print_tree(&right.borrow(), depth + 1);
        }
    }
}

#[warn(dead_code)]
pub fn do_day_18() {
    do_day_18_part1();
    do_day_18_part2();
}

pub fn do_day_18_part1() {
    info!("===============================================");
    info!("--- Day 18: Snailfish, Part One -  Nov 30, 2025");
    info!("===============================================");
    let filename = "input/day_18-sample-1.txt";
    // let filename = "input/day_18-sample-2.txt";
    // let filename = "input/day_18-input.txt";
    let (_, _, tree_list) = handle_input(filename);

    // Add all numbers sequentially: first + second, then + third, etc.
    if tree_list.is_empty() {
        info!("No trees to process");
        return;
    }

    let mut pivot_tree = tree_list[0].as_ref().unwrap().clone();
    debug!("tree[0] : {:#?}", pivot_tree.borrow());
    info!("The 1st tree[0]: {:#?}", tree_to_list(&pivot_tree));

    for i in 1..tree_list.len() {
        info!("Adding tree[{}]...", i);
        debug!("tree[{}] : {:#?}", i, tree_list[i].as_ref().unwrap().borrow());
        debug!("    Left  [{}]: {:#?}", i, tree_to_list(&pivot_tree));
        debug!("    Right [{}]: {:#?}", i, tree_to_list(tree_list[i].as_ref().unwrap()));
        pivot_tree = TreeNode::add(pivot_tree, tree_list[i].as_ref().unwrap().clone());
        debug!("    --> Result [{}]: {:#?}", i, tree_to_list(&pivot_tree));
    }
    // info!("Final result: ---------------\n{:#?}", pivot_tree);
    info!("[*] Final result as list: {}", tree_to_list(&pivot_tree));
    info!("[*] Final result as Tree: {:#?}", pivot_tree.as_ref().borrow());

    // Calculate and print magnitude
    let magnitude = pivot_tree.borrow().magnitude();
    info!("Magnitude of final result: {}", magnitude);
}

pub fn do_day_18_part2() {
    info!("===============================================");
    info!("--- Day 18: Snailfish, Part Two -  Dec 01, 2025");
    info!("===============================================");
    let filename = "input/day_18-sample-1.txt";
    // let filename = "input/day_18-sample-2.txt";
    // let filename = "input/day_18-input.txt";
    let (_input_lines, _, tree_list) = handle_input(filename);

    // Add all numbers sequentially: first + second, then + third, etc.
    if tree_list.is_empty() {
        info!("No trees to process");
        return;
    }

    let mut max_value = 0;
    let mut max_index = (0, 0);
    for i in 0..tree_list.len() {
        for j in 0..tree_list.len() {
            if i == j {
                continue;
            }
            // Deep copy 필수! add()가 원본 트리를 수정하므로
            let sum = TreeNode::add(
                clone_tree(tree_list[i].as_ref().unwrap()),
                clone_tree(tree_list[j].as_ref().unwrap()),
            );
            let magnitude = sum.borrow().magnitude();
            debug!("Magnitude of sum[{},{}]: {}", i, j, magnitude);
            max_value = max_value.max(magnitude);
            if magnitude == max_value {
                max_index = (i, j);
            }
        }
    }
    // let max_magnitude = *mag_list.iter().max().unwrap();
    info!(
        "The largest magnitude: {} (max_pair index=[{},{}])",
        max_value, max_index.0, max_index.1
    );
    info!(
        "The 1st of the max pair[{}] = {}",
        max_index.0,
        tree_to_list(tree_list[max_index.0].as_ref().unwrap())
    );
    info!(
        "The 2nd of the max pair[{}] = {}",
        max_index.1,
        tree_to_list(tree_list[max_index.1].as_ref().unwrap())
    );
    // Magnitude of sum[67,92]: 4763
}
