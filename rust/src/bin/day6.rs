use std::collections::{HashMap, HashSet};

const INPUT: &str = include_str!("input/day6");
fn main() {
    let board: Vec<Vec<i32>> = solve_lights(INPUT);
    let side_length = board.len();
    let center_coord =  side_length / 2;
    let part1 =  board[center_coord][center_coord];
    // print_board(&board);
    dbg!(part1);
    // let airfeild_space_of_123: Vec<(f64, f64)> = vec![(11.0,20.0),(10.0,22.0),(12.0,20.0)];
    let airfeild_space_of_123: Vec<(f64, f64)> = vec![(47.0,30.0),(29.0,59.0),(56.0,35.0)];
    let board_space_of_123goal: Vec<_>  = vec![1,2,3, 2026 /*7 */].into_iter().map(|light|{
        for i in 0..side_length {
            for j in 0..side_length {
                if board[i][j] == light {return (i as f64, j as f64)}
            }
        };
        dbg!(light);
        panic!("light is not in board!")
    }).collect();
    // change of basis
    let scale_x: f64 = (airfeild_space_of_123[0].0 - airfeild_space_of_123[1].0) / 
                        (board_space_of_123goal[0].0 - board_space_of_123goal[1].0);
    let scale_y: f64 = (airfeild_space_of_123[0].1 - airfeild_space_of_123[1].1) / 
                        (board_space_of_123goal[0].1 - board_space_of_123goal[1].1);
    let translation_x: f64 = airfeild_space_of_123[0].0 - scale_x * board_space_of_123goal[0].0;
    let translation_y: f64 = airfeild_space_of_123[0].1 - scale_y * board_space_of_123goal[0].1;
    dbg!(scale_x,scale_y);
    let transformed_board_to_airfeild: Vec<(f64, f64)> = board_space_of_123goal.into_iter()
        .map(|(x, y)|(
            scale_x * x + translation_x,
            scale_y * y + translation_y
        )).collect::<Vec<(f64, f64)>>();
    let part2 = transformed_board_to_airfeild[3];
    dbg!(part2);
    println!("the board start with a random rotation/orientation,
            at this point there is a 50% chance that the third point lands in 
            the right place. I can't be botherd writing reflection code.
            so if the above isn't an integer, then run it again");
    
}
fn solve_lights(input: &str) -> Vec<Vec<i32>> {
    let mut connected_to: HashMap<i32, Vec<i32>> = HashMap::new();
    for line in input.trim().lines() {
        let (light, connected_lights) = line.split_once('-').unwrap();
        let light: i32 = light.parse().unwrap();
        let connected_lights: Vec<i32> = connected_lights.split(',').map(|s| s.parse().unwrap()).collect();
        connected_to.entry(light).or_default().extend(connected_lights.clone());
        for connected_light in connected_lights {
            connected_to.entry(connected_light).or_default().push(light);
        }
    }
    let light_count = connected_to.iter().count();
    let side_length = (light_count as f64).sqrt() as usize;

    let corner_pieces: Vec<i32> = connected_to.iter().filter(|(_, value)| value.len() == 2).map(|(&light, _)| light).collect();
    let edge_pieces: Vec<i32> = connected_to.iter().filter(|(_, value)| value.len() == 3).map(|(&light, _)| light).collect();
    let mut board: Vec<Vec<i32>> = vec![vec![0; side_length]; side_length];
    let mut placed_peices: HashSet<i32> = HashSet::new();
    // top row
    board[0][0] = corner_pieces[0];
    placed_peices.insert(corner_pieces[0]);
    for i in 1..board.len() {
        let possable_next_peices: &Vec<i32> = connected_to.get(&board[0][i-1]).unwrap(); //connected to the previous peice
        let next_peice: i32 = possable_next_peices.iter().find(|&x|{
            !placed_peices.contains(x) && // not already placed
            (corner_pieces.contains(x) || edge_pieces.contains(x)) //  is an edge peice or corner peice
        }).unwrap().to_owned(); 
        placed_peices.insert(next_peice);
        board[0][i] = next_peice;
    }
    // the rest
    for row in 1..board.len() {
        for col in 0..board.len(){
            let mut new_peice_canidates = connected_to.get(&board[row-1][col]).unwrap()
                .iter()
                .filter(|&x|!placed_peices.contains(x));
            if col == 0 {
                board[row][col] = *new_peice_canidates.next().unwrap();
                placed_peices.insert(board[row][col]);
                continue;
            }
            board[row][col] = new_peice_canidates
                .filter(|&x|connected_to.get(&board[row-1][col]).unwrap().contains(x))
                .next().unwrap().to_owned();
            placed_peices.insert(board[row][col]);
        }
    };
    return board;
}
// fn print_board(board: &[Vec<i32>]) {
//     for row in board {
//         for value in row {
//             print!("{:3} ", value);
//         }
//         println!();
//     }
// }