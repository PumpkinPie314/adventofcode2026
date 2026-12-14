const INPUT: &str = include_str!("input/day8");

fn main() {
    let lines: Vec<&str> = INPUT.lines().collect();
    let seed: &str              = lines[0].split_whitespace().skip(1).next().unwrap();
    let mut password_start: usize   = lines[1].split_whitespace().skip(2).next().unwrap().parse().unwrap();
    let password_length: usize  = lines[2].split_whitespace().skip(2).next().unwrap().parse().unwrap();
    // part 1
    for pos in password_start..(password_start+password_length) {
        let pos = pos -1;
        print!("{}", get_char_at_position(seed, pos) as char)
    }
    println!();
    // part 2
    password_start += 100000000000000;
    for pos in password_start..(password_start+password_length) {
        let pos = pos -1;
        print!("{}", get_char_at_position(seed, pos) as char)
    }
}
fn get_char_at_position(seed: &str, pos: usize) -> char {
    if pos < seed.len() {
        return seed.chars().nth(pos).unwrap();
    }
    let generation = generation_from_position(seed, pos);
    let n = generation.floor() as usize -1;
    let placement_within_generation = 
        position_from_generation(seed, generation) - 
        position_from_generation(seed, generation.floor());
    get_char_at_position(seed, 2*n-placement_within_generation)
}
fn position_from_generation(seed: &str, generation: f64) -> usize {
    // sense all the positions of the seed were born at the same time,
    // you can't recover there position from there age
    assert!(generation != 0.0);
    let n = generation;
    let pos = seed.len() as f64 + (n * (n-1.0))/2.0;
    pos.round() as usize
}
fn generation_from_position(seed: &str, pos: usize)-> f64 {
    if pos < seed.len() {return 0.0}
    let n = pos as f64;
    let generation: f64 = 0.5+(0.25 +2.0*(n - seed.len() as f64)).sqrt();
    generation
}