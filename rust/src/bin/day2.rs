use std::collections::HashMap;

// const INPUT:&str = "obbvb";
const INPUT: &str = include_str!("input/day2");

fn main() {
    let roy: Vec<char> = "roygbv".chars().collect::<Vec<_>>().repeat(1000); // huge vector!
    let robot_instructions: Vec<char> = INPUT.chars().collect();
    let mut distance_traveled = 0; 
    // two pointers!
    for &current_instruction in &robot_instructions {
        // in this case, the for loop takes care of the first pointer,
        // and the second is disctance_traveled 
        loop {
            distance_traveled += 1;
            if roy[distance_traveled] == current_instruction {break;}
        }
    }
    dbg!(distance_traveled);
    // part 2
    let mut optimal_instructions = vec![];
    for color in "oygbvr".chars() {
        let number_of_this_color = robot_instructions.iter().filter(|&x|*x == color).count();
        optimal_instructions.append(&mut vec![color; number_of_this_color]);
    }
    
}







    // let mut roy = "roygbv".chars().cycle();
    // let robot_instructions = INPUT.chars();
    // let mut distance_traveled = -1; 
    //                     // -1 so when we land on the first tile, we are at 0
    // for ri in robot_instructions {
    //     loop {
    //         distance_traveled += 1;
    //         if roy.next().unwrap() == ri {break;}
    //     }
    // }
    // dbg!(distance_traveled);
    // // using vectors
    // let roy: Vec<char> = "roygbv".chars().collect::<Vec<_>>().repeat(1000); // huge vector!
    // let robot_instructions: Vec<char> = INPUT.chars().collect();
    // let mut distance_traveled = 0; 
    // let mut current_instruction_index = 0;
    // loop {
    //     if current_instruction_index >= robot_instructions.len() {break;}
    //     if roy[distance_traveled] == robot_instructions[current_instruction_index] {
    //         current_instruction_index += 1;
    //     }
    //     distance_traveled += 1;
    // }
    // dbg!(distance_traveled-1);
    // // using vecotrs and a for loop