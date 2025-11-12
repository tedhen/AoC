use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt")
        .expect("Failed to read input.txt");
    
    let mut floor = 0;
    
    for c in input.chars() {
        match c {
            '(' => floor += 1,
            ')' => floor -= 1,
            _ => {}
        }
    }
    
    println!("Final floor: {}", floor);
}