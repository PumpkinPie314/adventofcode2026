
const INPUT: &str = include_str!("tests/day8");
// const INPUT: &str = include_str!("input/day8");

fn main() {
    let lines: Vec<&str> = INPUT.lines().collect();
    let seed: &str              = lines[0].split_whitespace().skip(1).next().unwrap();
    let mut password_start: usize   = lines[1].split_whitespace().skip(2).next().unwrap().parse().unwrap();
    let password_length: usize  = lines[2].split_whitespace().skip(2).next().unwrap().parse().unwrap();
    password_start += 100_000_000_000_000;

    dbg!(seed, password_length, password_start);
    let mut marigold = seed.to_string();
    for n in 0.. {
        let to_add = marigold[n..n+n+1].to_string();
        for letter in to_add.bytes().rev() {
            marigold.push(letter as char);
        }
        // dbg!(&marigold);
        if n % 10000 == 0 {dbg!(marigold.len());}
        if marigold.len() >= password_start + password_length {break;}
    }
    dbg!(&marigold[password_start-1..password_start+password_length-1]);
}