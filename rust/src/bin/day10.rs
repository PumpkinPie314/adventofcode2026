use std::collections::{HashMap, VecDeque};

const INPUT: &str = include_str!("input/day10");
fn main() {
    let regions: Vec<HashMap<(i32, i32), char>> = INPUT
        .trim()
        .split("\n\n")
        .map(|region| {
            region
                .lines()
                .enumerate()
                .flat_map(|(row, line)| {
                    line.chars()
                        .enumerate()
                        .map(move |(col, ch)| ((row as i32, col as i32), ch))
                })
                .collect()
        })
        .collect();
    let dirs = [(-1, 0), (1, 0), (0, 1), (0, -1)];
    let distance_from_start = regions
        .iter()
        .map(|maze| {
            let robot_starts = maze
                .iter()
                .filter(|&(_, c)| *c == '@')
                .map(|(&x, _)| x)
                .collect::<Vec<_>>();
            // bfs
            let mut distance_walked: HashMap<(i32, i32), i32> =
                HashMap::from_iter(robot_starts.iter().map(|&x| (x, 0)));
            let mut queue = VecDeque::from_iter(robot_starts);
            while let Some(pos) = queue.pop_front() {
                let dis_walked = *distance_walked.get(&pos).unwrap();
                let neigbors = dirs
                    .iter()
                    .map(|x| (x.0 + pos.0, x.1 + pos.1))
                    .filter(|x| *maze.get(x).unwrap() != '#' && !distance_walked.contains_key(x))
                    .collect::<Vec<_>>();
                for neigb in neigbors {
                    distance_walked.insert(neigb, dis_walked + 1);
                    queue.push_back(neigb);
                }
            }
            distance_walked
        })
        .collect::<Vec<_>>();
    let shelter_positions = regions
        .iter()
        .map(|region| {
            region
                .iter()
                .filter(|&(_, c)| *c == 'S')
                .map(|(&x, _)| x)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let part1: i64 = distance_from_start
        .iter()
        .zip(shelter_positions.iter())
        .map(|(dist_map, shelters)| {
            shelters
                .iter()
                .map(|shelt| dist_map.get(shelt).unwrap())
                .sum::<i32>() as i64
        })
        .product::<i64>();
    dbg!(part1);
    
}
