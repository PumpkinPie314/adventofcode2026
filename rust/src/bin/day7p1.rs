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


