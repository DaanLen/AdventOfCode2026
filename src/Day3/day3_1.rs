use std::fs;
use std::path::Path;
use std::cmp;

pub fn solve_problem() {
    //load input data
    let forrest_definition = fs::read_to_string(Path::new("data/Day3/input.txt"))
        .expect("Something went wrong reading the file");

    let forrest = Forrest::new(forrest_definition);

    println!("The forrest is {} by {}",{forrest.height},{forrest.width});

    let mut total_squares=0;
    let mut current_line = 0;
    //loop through all chars of each line. If the current value is a tree ('#'), check squares of increasing sizes
    for line in forrest.layout.iter().take(forrest.height.saturating_sub(1)) {
        let mut current_column = 0;
        for c in line.iter().take(forrest.width.saturating_sub(1)) {
            if *c == '#' {
                //Current location is a tree, check increasing indices in square pattern for trees
                println!("I'm a tree!");
                let found_squares = forrest.find_squares(current_line, current_column);
                total_squares += found_squares;
            }
            current_column += 1;
        }
        current_line += 1;
    }

    println!("The total number of squares is {}", total_squares);
}

struct Forrest{
    layout: Vec<Vec<char>>,
    height: usize,
    width: usize
}
impl Forrest{
    fn new(definition: String) -> Self{
        let height = definition.lines().count();
        let width = definition.lines().next().unwrap().len();

        let layout = definition.lines().map(|line| line.chars().collect()).collect();

        Self {layout,
            height,
            width}
    }

    fn find_squares(&self, line: usize, column: usize) -> usize{
        //Do code
        let mut found_squares:usize = 0;

        println!("Current location is: {line}, {column}");
        //First check which direction is closest to the edge (determines how many iterations we can check:
        let max_line_iter = self.height - line;
        let max_col_iter = self.width - column;

        let max_iter = cmp::min(max_line_iter, max_col_iter);

        for iter in 1..max_iter{
            let tree1_check = Self::is_tree(self.layout[line+iter][column]);
            let tree2_check = Self::is_tree(self.layout[line+iter][column+iter]);
            let tree3_check = Self::is_tree(self.layout[line][column+iter]);
            if(tree1_check & tree2_check & tree3_check){
                println!("Found squares at line: {}, column: {}, with distance {}", line, column, iter);
                found_squares+=1;
            }
        }

        return found_squares;
    }

    fn is_tree(input:char) -> bool{
        return input == '#';
    }
}
