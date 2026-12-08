use std::collections::{HashMap, HashSet};

const INPUT: &str = include_str!("input/day7");

#[derive(Debug, Clone)]
enum Instruction {
    Location ((i32, i32)),
    From ((i32, i32), String),
    Between (String, String),
}
fn main() {
    let location_instructions: HashMap<String, Instruction> = INPUT.trim().lines().map(parse_instruction).collect();
    let mut locations_memo: HashMap<&str, (i32, i32)> = HashMap::new();
    let part1 = find_location_of("SHOVEL", &location_instructions, &mut locations_memo);
    dbg!(part1);

}
fn parse_instruction(line: &str) -> (String, Instruction) {
    let words: Vec<&str> = line.split_whitespace().collect();
    let instr: Instruction = match words.len() {
        4 => Instruction::Location(parse_location(words[3])),
        5 => Instruction::From(parse_location(words[2]), words[4].to_string()),
        6 => Instruction::Between(words[3].to_string(), words[5].to_string()),
        _ => panic!("bad input")
    };
    return (words[0].to_string(), instr)
}
fn find_location_of<'a, 'b>(thing: &'b str, instructions: &'a HashMap<String, Instruction>, locations_memo: &mut HashMap<&'b str, (i32, i32)>)-> (i32, i32) 
    where 'a: 'b
{
    if let Some(pos) = locations_memo.get(thing) {
        return *pos;
    }
    match instructions.get(thing).unwrap() {
        Instruction::Location(pos) => return *pos,
        Instruction::From(delta, other_thing) => {
            let pos = find_location_of(other_thing, instructions, locations_memo);
            let thing_location = (pos.0 + delta.0, pos.1 + delta.1);
            locations_memo.insert(thing, thing_location);
            return thing_location;
        },
        Instruction::Between(between1, between2) => {
            let pos1 = find_location_of(between1, instructions, locations_memo);
            let pos2 = find_location_of(between2, instructions, locations_memo);
            let thing_location = (
                (pos1.0 + pos2.0) / 2,
                (pos1.1 + pos2.1) / 2
            );
            locations_memo.insert(thing, thing_location);
            return thing_location;
        },
    }
}
fn parse_location (word: &str) -> (i32, i32) {
    let mut pos = word.split(',')
        .map(|x|x.parse::<i32>().unwrap());
    return (pos.next().unwrap(), pos.next().unwrap());
}



    // let location_instructions: HashMap<String, Instruction> = location_instructions.clone().into_iter()
    //     .filter(|(k, instruction)|{
    //         match instruction {
    //             Instruction::Location(_) => true,
    //             Instruction::From(_, other_thing) => {
    //                 location_instructions.contains_key(other_thing)
    //             },
    //             Instruction::Between(between1, between2) => {
    //                 location_instructions.contains_key(between1) &&
    //                 location_instructions.contains_key(between2)
    //             },
    //         }
    //     })
    //     .collect();



// #[derive(Debug, Clone)]
// enum Instruction {
//     Location ((i32, i32)),
//     From ((i32, i32), String),
//     Between (String, String),
// }
// impl Instruction {
//     fn relies_on(&self) -> Vec<&str>{
//         match self {
//             Instruction::Location(_) => vec![],
//             Instruction::From(_, a) => vec![a],
//             Instruction::Between(a, b) => vec![a, b],
//         }
//     }
// }
// fn main() {
//     let location_instructions: HashMap<String, Instruction> = INPUT.trim().lines().map(parse_instruction).collect();
//     let mut locations_memo: HashMap<&str, (i32, i32)> = HashMap::new();
//     let part1 = find_location_of("SHOVEL", &location_instructions, &mut locations_memo);
//     dbg!(part1);
//     // dbg!(INPUT.trim().lines().count(), location_instructions.iter().count());
//     // assert!(INPUT.trim().lines().count() == location_instructions.iter().count());
    
//     // for part 2 there are bad instructions(unsolvable), and there are multiple instructions leading to the same thing!
//     let all_instructions: Vec<(String, Instruction)> = INPUT.trim().lines().map(parse_instruction).collect();
//     let mut reachable: HashSet<&str> = HashSet::new();
//     loop {
//         let num_reachable = reachable.len();
//         dbg!(reachable.len());
//         for (thing, instr) in all_instructions.iter() {
//             if reachable.contains(&thing.as_str()) {continue;}
//             // if there is an instruction that points right to me, then i am reachable
//             if matches!(&instr, Instruction::Location(_)){
//                 reachable.insert(thing);
//             }
//             // if everything in the instructions to find me is reachable, then i am reachable
//             if instr.relies_on().iter().all(|&relied_on_thing| reachable.contains(&relied_on_thing)) {
//                 reachable.insert(thing);
//             }
//         }
//         if num_reachable == reachable.len() {break;}
//     }
//     dbg!(reachable.contains("X"));
//     // println!("{:?}", reachable);
//     let location_instructions: HashMap<String, Instruction> = all_instructions.iter()
//         .filter(|(thing, instr)| {
//             instr.relies_on().iter().all(|x|reachable.contains(x))
//         })
//         .map(|x|x.to_owned())
//         .collect();


//     let part2 = find_location_of("X", &location_instructions, &mut locations_memo);
//     dbg!(part2);

// }
// fn parse_instruction(line: &str) -> (String, Instruction) {
//     let words: Vec<&str> = line.split_whitespace().collect();
//     let instr: Instruction = match words.len() {
//         4 => Instruction::Location(parse_location(words[3])),
//         5 => Instruction::From(parse_location(words[2]), words[4].to_string()),
//         6 => Instruction::Between(words[3].to_string(), words[5].to_string()),
//         _ => panic!("bad input")
//     };
//     return (words[0].to_string(), instr)
// }
// fn find_location_of<'a, 'b>(thing: &'b str, instructions: &'a HashMap<String, Instruction>, locations_memo: &mut HashMap<&'b str, (i32, i32)>)-> (i32, i32) 
//     where 'a: 'b
// {
//     if let Some(pos) = locations_memo.get(thing) {
//         return *pos;
//     }
//     match instructions.get(thing).unwrap() {
//         Instruction::Location(pos) => return *pos,
//         Instruction::From(delta, other_thing) => {
//             let pos = find_location_of(other_thing, instructions, locations_memo);
//             let thing_location = (pos.0 + delta.0, pos.1 + delta.1);
//             locations_memo.insert(thing, thing_location);
//             return thing_location;
//         },
//         Instruction::Between(between1, between2) => {
//             let pos1 = find_location_of(between1, instructions, locations_memo);
//             let pos2 = find_location_of(between2, instructions, locations_memo);
//             let thing_location = (
//                 (pos1.0 + pos2.0) /2,
//                 (pos1.1 + pos2.1) /2
//             );
//             locations_memo.insert(thing, thing_location);
//             return thing_location;
//         },
//     }
// }
// fn parse_location (word: &str) -> (i32, i32) {
//     let mut pos = word.split(',')
//         .map(|x|x.parse::<i32>().unwrap());
//     return (pos.next().unwrap(), pos.next().unwrap());
// }
