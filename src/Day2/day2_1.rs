use std::fs;
use std::path::Path;

pub fn solve_problem() {
    //initialise given inputs
    let waypoints = ['r','o','y','g','b','v'];
    let start_char = 'r';
    let max_step = waypoints.len();

    //read input
    let program = fs::read_to_string(Path::new("data/Day2/input.txt"))
        .expect("Something went wrong reading the file");

    let instructions = program.trim_end().chars();
    let mut steps = 0;
    let mut current_char = start_char;
    let mut current_index = waypoints
        .iter()
        .position(|&x| x == current_char)
        .expect("waypoint not found");

    //Loop over all instructions
    for instruction in instructions{
        println!("the new instruction is: {:?}", instruction);
        //if new position is the same 'loop' around the waypoints
        if instruction == current_char{
            println!("looping around, weeeee!");
            steps += max_step;
            println!("the total amount of steps is: {:?}", steps);
            continue;
        }

        //find index of new step
        let new_index = waypoints.iter()
            .position(|&x| x == instruction)
            .expect("waypoint not found");
        println!("the index of new location: {:?}", new_index);

        //check difference and apply
        if new_index > current_index {
            let step = new_index - current_index;
            println!("steps between new index {new_index} and old index {current_index}: {:?}", step);
            steps += step;
        }
        else{
            let step = max_step - (current_index - new_index);
            println!("steps between new index {new_index} and old index {current_index}: {:?}", step);
            steps += step;
        }


        //update new position
        current_char = instruction;
        current_index = new_index;
        println!("the total amount of steps is: {:?}", steps);
    }
}

