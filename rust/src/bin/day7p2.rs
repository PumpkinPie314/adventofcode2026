use nalgebra::DMatrix;

const INPUT: &str = include_str!("input/day7");

#[derive(Debug, Clone, Copy)]
enum Instruction {
    // here, usize's are used to index into the vector of strings
    Location (usize, (f64, f64)),
    From (usize, ((f64, f64), usize)),
    Between (usize, (usize, usize)),
}
fn main() {
    // for part 2 there are bad instructions(unsolvable), and there are multiple instructions leading to the same thing!
    // so we can't have a hashmap, because it won't store 2 instructions that point ot the same guy
    let mut things: Vec<String> = Vec::new();
    let all_instructions: Vec<Instruction> = INPUT.trim().lines().map(|line|parse_instruction(line, &mut things)).collect();
    let num_instructions = all_instructions.len();
    // add everything to a big matrix and solve it as a system of equations
    let mut b_x = vec![0.0; num_instructions];
    let mut b_y = vec![0.0; num_instructions];
    let mut a: Vec<Vec<f64>> = vec![vec![0.0; things.len()]; num_instructions];
    for (instr_i, instr) in all_instructions.into_iter().enumerate(){
        let mut row_of_a = vec![0.0; things.len()];
        match instr {
            Instruction::Location(thing, (thing_x, thing_y)) => {
                row_of_a[thing] = 1.0;
                (b_x[instr_i], b_y[instr_i] ) = (thing_x, thing_y);
            },
            Instruction::From(thing, ((offset_x, offset_y), from_thing)) => {
                // thing - from_thing = offset
                row_of_a[thing] = 1.0;
                row_of_a[from_thing] = -1.0;
                (b_x[instr_i], b_y[instr_i] ) = (offset_x, offset_y);
            },
            Instruction::Between(middle_thing, (thing1, thing2)) => {
                // middle_thing = (thing1 + thing2)/2 ->
                // 2*middle_thing - thing1 -  thing2 = 0
                row_of_a[middle_thing] = 2.0;
                row_of_a[thing1] = -1.0;
                row_of_a[thing2] = -1.0;
            },
        }
        a[instr_i] = row_of_a;
    };
    let a = DMatrix::from_row_iterator(num_instructions, things.len(), 
        a.into_iter().flatten()
    );
    let b = DMatrix::from_iterator(num_instructions, 2, 
    b_x.into_iter().chain(b_y.into_iter()));
    dbg!("starting svd, this may take awhile...");
    let svd: DMatrix<_> = a.clone().svd(true, true).solve(&b, 1e-12).unwrap();
    dbg!("finished!");
    let find = |x:&str, mut things: &mut Vec<String>| {
        let i = get_things_index(x.to_string(), &mut things);
        let x = svd[(i, 0)].round() as i32;
        let y = svd[(i, 1)].round() as i32;
        return (x, y);
    };
    dbg!(find("SHOVEL", &mut things));
    dbg!(find("X", &mut things));

}
fn parse_instruction(line: &str, mut things: &mut Vec<String>) -> Instruction {
    let words: Vec<&str> = line.split_whitespace().collect();
    let thing = get_things_index(words[0].to_owned(), &mut things);
    let instr: Instruction = match words.len() {
        4 => Instruction::Location(thing, 
            parse_location(words[3])
        ),
        5 => Instruction::From(thing, (
            parse_location(words[2]),
            get_things_index(words[4].to_owned(), &mut things)
        )),
        6 => Instruction::Between(thing, (
            get_things_index(words[3].to_owned(), &mut things),
            get_things_index(words[5].to_owned(), &mut things)
        )),
        _ => panic!("bad input")
    };
    return instr;
}
fn get_things_index(thing: String, things: &mut Vec<String>) -> usize{
    for i in 0..things.len() {
        if things[i] == thing {return i;}
    };
    things.push(thing);
    return things.len()-1;
}
fn parse_location(word: &str) -> (f64, f64) {
    let mut pos = word.split(',')
        .map(|x|x.parse::<f64>().unwrap());
    return (pos.next().unwrap(), pos.next().unwrap());
}