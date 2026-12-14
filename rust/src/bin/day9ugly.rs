use std::collections::HashMap;

const INPUT: &str = include_str!("tests/day9");
const DIRS: [(i32, i32); 4] = [(-1, 0), (0, -1), (1, 0), (0, 1)];
fn main() {
    let (above, left, below, right) = (DIRS[0], DIRS[1], DIRS[2], DIRS[3]);
    let tiles: Vec<(char, Vec<(i32, i32)>)> = vec![
        ('.', vec![above, left, below, right]),
        ('|', vec![above, below]),
        ('-', vec![left, right]),
        ('F', vec![below, right]),
        ('7', vec![left, below]),
        ('L', vec![above, right]),
        ('J', vec![above, left]),
        ('#', vec![]),
    ];
    let height = INPUT.lines().count() as i32;
    let width = INPUT.lines().next().unwrap().chars().count() as i32;
    let mut grid: HashMap<(i32, i32), char> = INPUT
        .lines()
        .enumerate()
        .flat_map(|(r, line)| {
            line.chars()
                .enumerate()
                .map(move |(c, tile)| ((r as i32, c as i32), tile))
        })
        .collect();

    print_grid(&grid, width, height);
    loop {
        let mut new_grid = grid.clone();
        for (pos, tile) in &grid {
            // if *pos != (0, 5) {continue;}
            if *tile != '.' {
                continue;
            }
            let neighbors = DIRS
                .map(|delta| (pos.0 + delta.0, pos.1 + delta.1))
                .into_iter()
                .filter(|&(r, c)| r >= 0 && c >= 0 && r < height && c < width);
            // .filter(|&p| "#"(|x|x ==grid.get(&p).unwrap()));
            let neighbors_that_want_to_connect_to_me = neighbors.filter(|p| {
                let neighbors_tile = grid.get(&p).unwrap();
                let mut neighbor_pointing_towards = tiles
                    .iter()
                    .find(|(t, _)| t == neighbors_tile)
                    .unwrap()
                    .1
                    .iter()
                    .map(|delta| (p.0 + delta.0, p.1 + delta.1));
                neighbor_pointing_towards.any(|x| x == *pos)
            });
            if neighbors_that_want_to_connect_to_me.clone().count() != 2 {
                continue;
            }
            let directions_i_would_like_to_connect: Vec<(i32, i32)> =
                neighbors_that_want_to_connect_to_me
                    .map(|p| (p.0 - pos.0, p.1 - pos.1))
                    .collect();
            let new_tile_for_me = tiles
                .iter()
                .find(|&(tile, dirs)| {
                    dirs.iter()
                        .all(|x| directions_i_would_like_to_connect.contains(x))
                        && directions_i_would_like_to_connect
                            .iter()
                            .all(|x| dirs.contains(x))
                })
                .unwrap()
                .0;
            *new_grid.get_mut(pos).unwrap() = new_tile_for_me;
        }
        if grid == new_grid {
            break;
        }
        print_grid(&new_grid, width, height);
        grid = new_grid;
    }
}
fn add_positions(p1: (i32, i32), p2: (i32, i32)) -> (i32, i32) {
    (p1.0 + p2.0, p1.1 + p2.1)
}
fn print_grid(grid: &HashMap<(i32, i32), char>, width: i32, height: i32) {
    for r in 0..height {
        for c in 0..width {
            print!("{}", grid.get(&(r, c)).unwrap_or(&' '));
        }
        println!();
    }
    println!();
}
