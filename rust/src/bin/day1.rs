use itertools::Itertools;
const INPUT: &str= include_str!("input/day1");
fn main() {
    let mut counts = INPUT.clone().split('\n').into_iter().counts().into_iter().collect::<Vec<_>>();
    counts.sort_by_key(|(_id, count)| *count);
    counts.reverse(); // comment this line for part 2
    let first_three = &counts[..3];
    dbg!(first_three.into_iter().map(|(id, _)| id.parse::<usize>().unwrap()).product::<usize>());
}