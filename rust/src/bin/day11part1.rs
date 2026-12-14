#[derive(Debug, Clone, Copy, Default)]
struct Instruction {
    negate: bool,
    summand: i64,
    predicate: Option<Predicate>,
}   
#[derive(Debug, Clone, Copy)]
enum Predicate {
    GreaterThan(i64),
    LessThan(i64),
}
impl Predicate {
    fn satisfies(&self, x: i64) -> bool {
        match self {
            Predicate::GreaterThan(b) => x > *b,
            Predicate::LessThan(b) => x < *b,
        }
    }
}
fn parse_instruction(line: &str) -> Instruction {
    let words: Vec<&str> = line.split_whitespace().collect();
    let negate = words[3] == "-";
    let summand = [words[2], words[4]].iter().filter_map(|x|x.parse().ok()).next().unwrap();
    let mut predicate = None;
    if words.contains(&"if") {
        predicate = Some(match words[7] {
            "<" => Predicate::LessThan(words[8].parse().unwrap()),
            ">" => Predicate::GreaterThan(words[8].parse().unwrap()),
            _ => panic!()
        })
    }
    Instruction { negate, summand, predicate}
}
use std::mem;
const INPUT: &str = include_str!("tests/day11.txt");
fn main() {
    let instructions = INPUT.trim().lines().map(parse_instruction);
    let mut acc = 2026;
    for instr in instructions.clone() {
        acc = apply_instruction(acc, instr);
    }
    let part1 = acc;
    dbg!(part1);
    let mut starting_nums_that_will_make2026 = Vec::from([2026]);
    let mut swap = Vec::new();
    for instr in instructions.rev() {
        for target in &starting_nums_that_will_make2026{
            nums_that_will_make_target_given_instruction(*target, instr)
                .iter()
                .filter_map(|&x| x)
                .for_each(|x| {
                    swap.push(x);
                });
        }
        swap.sort();
        swap.dedup();
        mem::swap(&mut starting_nums_that_will_make2026, &mut swap);
        println!("{:?}", starting_nums_that_will_make2026);
        swap.clear();
    }
    // dbg!(&starting_nums_that_will_make2026);
    let part2 = starting_nums_that_will_make2026.iter().count();
    dbg!(part2); // this part 2 works for the test, but takes too much memory for my input. see the other file for working solution
}
fn apply_instruction(input: i64, instr: Instruction) -> i64 {
    let mut acc = input;
    if let Some(predicate) = instr.predicate {
        if !predicate.satisfies(acc) {
            return input;
        }
    }
    if instr.negate {
        acc = -acc
    };
    acc += instr.summand;
    acc
}
fn nums_that_will_make_target_given_instruction(
    target: i64,
    instr: Instruction,
) -> [Option<i64>; 2] {
    let source = (target - instr.summand) * if instr.negate { -1 } else { 1 };
    if let Some(predicat) = instr.predicate {
        let target_passes = predicat.satisfies(target);
        let source_passes = predicat.satisfies(source);
        match (source_passes, target_passes) {
            (true, true) => [Some(source), None],
            (true, false) => [Some(source), Some(target)],
            (false, true) => [None, None],
            (false, false) => [Some(target), None],
        }
    } else {
        [Some(source), None]
    }
}
