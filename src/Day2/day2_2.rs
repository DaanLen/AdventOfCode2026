use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub fn solve_problem() {
    //initialise given inputs
    let waypoints = ['r','o','y','g','b','v'];
    let max_step = waypoints.len();

    //read input
    let program = fs::read_to_string(Path::new("data/Day2/input.txt"))
        .expect("Something went wrong reading the file");

    let instructions = program.trim_end().chars();
    let mut steps = 0;

    let mut instruction_counts = HashMap::new();


    for instruction in instructions {
        *instruction_counts.entry(instruction).or_insert(0) += 1;
    }

    println!("{:?}", instruction_counts);

    steps = max_step*instruction_counts[&waypoints[0]]
        + max_step*instruction_counts[&waypoints[1]] - 1
        + max_step*instruction_counts[&waypoints[3]] - 2
        + max_step*instruction_counts[&waypoints[4]] - 1
        + max_step*instruction_counts[&waypoints[5]] - 1;

    println!("Steps: {}", steps);
}

