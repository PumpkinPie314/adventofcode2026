use grid::*;

const INPUT: &str = include_str!("tests/day3");

fn main() {
    let grid: Vec<Vec<bool>> = INPUT.lines().map(|line|{
        line.chars().map(is_tree).collect()
    }).collect();
    let grid = Grid::from(grid);
    dbg!(grid);
}
fn is_tree(c: char) -> bool {
    c == '#'
}