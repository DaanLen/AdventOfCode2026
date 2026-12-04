use std::fs;
use std::path::Path;

pub fn solve_problem() {
    let contents = fs::read_to_string(Path::new("data/Day1/input.txt"))
        .expect("Something went wrong reading the file");

    let numbers: Vec<i32> = contents
        .lines()
        .map(|line| line.trim().parse::<i32>()
            .expect("line is not an integer"))
        .collect();

    let max_number = numbers.iter().max().unwrap_or(&0);

    //initialise usage array, all 0 for each number
    let mut usage_array: Vec<i32> = vec![0;(max_number+1) as usize];

    //for each number, increment value of usage array by 1
    for &num in &numbers{
        usage_array[num as usize] += 1;
    }

    //create tuple that maps idex and value, order the list and take the 3 highest
    let mut indexed_usage: Vec<(usize, i32)> = usage_array
        .iter()
        .enumerate()
        .map(|(idx, &val)| (idx, val))
        .filter(|&(_, val)| val > 0)
        .collect();

    println!("The index usages are: {:?}", indexed_usage);
    indexed_usage.sort_by(|a, b| b.1.cmp(&a.1));

    let top_3_indices: Vec<usize> = indexed_usage
        .iter()
        .take(3)
        .map(|&(idx, _)| idx)
        .collect();

    println!("The indices of the 3 highest values are: {:?}", top_3_indices);

    let result: usize = top_3_indices.iter().product();
    println!("The product of these indices is: {}", result);

    indexed_usage.sort_by(|a, b| a.1.cmp(&b.1));

    let bottom_3_indices: Vec<usize> = indexed_usage
        .iter()
        .take(3)
        .map(|&(idx, _)| idx)
        .collect();

    println!("The indices of the 3 lowest values are: {:?}", bottom_3_indices);

    let result: usize = bottom_3_indices.iter().product();
    println!("The product of these indices is: {}", result);
}

