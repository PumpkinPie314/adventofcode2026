use std::{collections::{BinaryHeap, HashMap, VecDeque}, hash::Hash};

const INPUT: &str = include_str!("input/day10");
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
            let mut starting_state = State{
                current_positions: robots_starts,
                f_score: 0
            };
            // dbg!(&starting_state);
            starting_state.f_score = starting_state.get_error(&distance_to_shelter);
            // A* !
            // this time, every 'state' is combonation of all the robots in a region

            // error is a sum of how far each robot is from their shelter,
            //  this is used for the A* huristic

            let mut g_score: HashMap<State, i32> = HashMap::new();
            let mut open_set: BinaryHeap<State> = BinaryHeap::new();
            g_score.insert(starting_state.clone(), 0);
            open_set.push(starting_state);
            while let Some(mut state) = open_set.pop() {
                if state.current_positions
                    .iter()
                    .map(|x| distance_to_shelter.get(x).unwrap())
                    .sum::<i32>() == 0 
                {
                    return g_score[&state];
                }
                let current_g = *g_score
                    .get(&state)
                    .expect(&format!("state not found: {:?}", &state));
                if state.f_score > current_g + state.get_error(&distance_to_shelter){
                    continue;
                }
                for dir in DIRS {
                    let mut neighbor = state.broadcast_region_instruction(&distance_to_shelter, dir);
                    let new_g = current_g + 1;
                    if !g_score.contains_key(&neighbor){
                        // new state
                        g_score.insert(neighbor.clone(), new_g);
                    } else if new_g < g_score[&neighbor] {
                        // found a quicker path
                        *g_score.get_mut(&neighbor).unwrap() = new_g
                    } else {
                        continue;
                    }
                    neighbor.f_score = g_score[&neighbor] + neighbor.get_error(&distance_to_shelter);
                    open_set.push(neighbor);
                }
            }
            unreachable!()
        })
        // .collect::<Vec<_>>();
        .product::<i32>();
    dbg!(part2);
}

#[derive(Debug, Clone)]
struct State {
    current_positions: Vec<(i32, i32)>,
    f_score: i32
}
impl  State  {
    fn broadcast_region_instruction(
        &mut self,
        distance_from_shelter: &HashMap<(i32, i32), i32>,
        instr: (i32, i32),
    ) -> State {
        let mut state = self.clone();
        for robot in state.current_positions.iter_mut() {
            let desired_pos = (robot.0 + instr.0, robot.1 + instr.1);
            // if it would move into a crystal, don't move it
            if !distance_from_shelter.contains_key(&desired_pos) {
                continue;
            }
            *robot = desired_pos;
        }
        return state;
    }
    // h() huristic
    fn get_error(&self, distance_to_shelter: &HashMap<(i32, i32), i32>,) -> i32 {
        *self.current_positions
            .iter()
            .map(|x| distance_to_shelter.get(x).unwrap())
            .max()
            .unwrap()
    }
}
impl Hash for State {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.current_positions.hash(state);
    }
}
impl Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.f_score.cmp(&other.f_score).reverse()
    }
}
impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(
            self.f_score.cmp(&other.f_score).reverse()
        )
    }
}
impl Eq for State {
    
}
impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        self.current_positions == other.current_positions
    }
}