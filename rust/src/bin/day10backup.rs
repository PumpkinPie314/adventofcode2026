use std::{collections::{BinaryHeap, HashMap, VecDeque}, hash::Hash};

const INPUT: &str = include_str!("tests/day10");
const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, 1), (0, -1)];
fn parse_input(input: &str) -> Vec<HashMap<(i32, i32), char>> {
    input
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
        .collect()
}
fn bfs_mazes(regions: Vec<HashMap<(i32, i32), char>>) -> Vec<HashMap<(i32, i32), i32>> {
    regions
        .into_iter()
        .map(|maze| {
            let target_shelters = maze
                .iter()
                .filter(|&(_, c)| *c == 'S')
                .map(|(&x, _)| x)
                .collect::<Vec<_>>();
            // bfs!
            let mut distance_walked: HashMap<(i32, i32), i32> =
                HashMap::from_iter(target_shelters.iter().map(|&x| (x, 0)));
            let mut queue = VecDeque::from_iter(target_shelters);
            while let Some(pos) = queue.pop_front() {
                let dis_walked = *distance_walked.get(&pos).unwrap();
                let neigbors = DIRS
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
        .collect::<Vec<_>>()
}
fn main() {
    let regions: Vec<HashMap<(i32, i32), char>> = parse_input(INPUT);
    let robot_positions = regions
        .iter()
        .map(|region| {
            region
                .iter()
                .filter(|&(_, c)| *c == '@')
                .map(|(&x, _)| x)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let distance_from_shelter: Vec<HashMap<(i32, i32), i32>> = bfs_mazes(regions);
    let part1: i64 = distance_from_shelter
        .iter()
        .zip(robot_positions.iter())
        .map(|(dist_map, robots)| {
            robots
                .iter()
                .map(|rob| dist_map.get(rob).unwrap())
                .sum::<i32>() as i64
        })
        .product::<i64>();
    dbg!(part1);
    let regions: Vec<(HashMap<(i32, i32), i32>, Vec<(i32, i32)>)> = distance_from_shelter
        .into_iter()
        .zip(robot_positions.into_iter())
        .collect::<Vec<_>>();
    let part2 = regions
        .into_iter()
        // .take(1)
        .map(|(distance_to_shelter, robots_starts)| {
            let starting_state = State{
                distance_from_shelter: &distance_to_shelter,
                current_positions: robots_starts,
                instructions_broadcasted: 0
            };
            // A* !
            // this time, every 'state' is combonation of all the robots in a region

            // error is a sum of how far each robot is from their shelter,
            //  this is used for the A* huristic

            let mut map: HashMap<State, i32> = HashMap::new();
            let mut queue: BinaryHeap<State> = BinaryHeap::new();
            map.insert(starting_state.clone(), 0);
            queue.push(starting_state);
            while let Some(mut state) = queue.pop() {
                if state.get_error() == 0 {
                    return map[&state];
                }
                for dir in DIRS {
                    let neighbor = state.broadcast_region_instruction(dir);
                    if !map.contains_key(&neighbor){
                        map.insert(neighbor, map[&state] +1);
                    }
                }
            }
            unreachable!()
        })
        .collect::<Vec<_>>();
    dbg!(part2);
}

#[derive(Debug, Eq, PartialEq, Clone)]
struct State<'a> {
    distance_from_shelter: &'a HashMap<(i32, i32), i32>,
    current_positions: Vec<(i32, i32)>,
    instructions_broadcasted: i32
}
impl<'a> Hash for State<'a> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.current_positions.hash(state);
    }
}
impl<'a>  State <'a> {
    fn broadcast_region_instruction(
        &mut self,
        instr: (i32, i32),
    ) -> State<'a> {
        let mut state = self.clone();
        for robot in state.current_positions.iter_mut() {
            let desired_pos = (robot.0 + instr.0, robot.1 + instr.1);
            // if it would move into a crystal, don't move it
            if !self.distance_from_shelter.contains_key(&desired_pos) {
                continue;
            }
            *robot = desired_pos;
        }
        self.instructions_broadcasted += 1;
        return state;
    }
    // h() huristic
    fn get_error(&self) -> i32 {
        self.current_positions
            .iter()
            .map(|x| self.distance_from_shelter.get(x).unwrap())
            .sum()
    }
}

impl<'a> Ord for State<'a> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            self.get_error().cmp(&other.get_error())
    }
}
impl<'a> PartialOrd for State<'a> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(
            self.get_error().cmp(&other.get_error()),
        )
    }
}