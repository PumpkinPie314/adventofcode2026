use std::mem;
const INPUT: &str = include_str!("tests/day11.txt");
fn main() {
    let instructions: Vec<(f64, f64, Option<(f64, bool)>)> = INPUT
        .trim()
        .lines()
        .map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let translate = [words[2], words[4]]
                .iter()
                .filter_map(|x| x.parse().ok())
                .next()
                .unwrap();
            let scale = if words[3] == "-" { -1.0 } else { 1.0 };
            let slice: Option<(f64, bool)> = if words.contains(&"if") {
                let n = words[8].parse().unwrap();
                let take_right = words[7] == ">";
                let slice_at = if take_right { n + 1.0 } else { n };
                Some((slice_at, take_right))
            } else {
                None
            };
            (translate, scale, slice)
        })
        .collect::<Vec<_>>();
    let mut number_line: Vec<[f64; 3]> = Vec::from_iter([[f64::NEG_INFINITY, 1.0, f64::INFINITY]]);

    for instr in instructions.into_iter() {
        let (translate, scale, slice) = instr;
        let transform = (translate, scale);
        if let Some((slice_at, take_right)) = slice {
            let mut left = number_line.clone();
            let mut right = slice_number_line(&mut left, slice_at);
            if take_right {
                transform_number_line(&mut right, transform);
            } else {
                transform_number_line(&mut left, transform);
            }
            merge_number_lines(&mut left, right);
            number_line = left;
        } else {
            transform_number_line(&mut number_line, transform);
        }
    }
    let part2 = num_ways_to_reach_x(number_line, 2026.0);
    dbg!(part2);
}
fn num_ways_to_reach_x(number_line: Vec<[f64; 3]>, x: f64) -> f64 {
    let [_, num, _] = number_line
        .iter()
        .find(|[start, _, end]| *start <= x && x < *end)
        .unwrap();
    *num
}
fn transform_number_line(number_line: &mut Vec<[f64; 3]>, transform: (f64, f64)) {
    let (translate, scale) = transform;
    number_line.iter_mut().for_each(|[left, _, right]| {
        *left = (*left * scale) + translate;
        *right = (*right * scale) + translate;
        if scale.is_sign_negative() {
            *left += 1.0;
            *right += 1.0;
            mem::swap(left, right);
        }
    });
    if scale.is_sign_negative() {
        number_line.reverse();
    }
}
fn slice_number_line(mut left: &mut Vec<[f64; 3]>, node: f64) -> Vec<[f64; 3]> {
    new_node(&mut left, node);
    // dbg!(&number_line);
    let slice_index = left
        .iter()
        .position(|&[start, _, _]| start == node)
        .expect(&format!("no segment starts with {}", node));
    let mut right = left.split_off(slice_index);
    right.insert(0, [f64::NEG_INFINITY, 0.0, node]);
    left.push([node, 0.0, f64::INFINITY]);
    right
}
fn merge_number_lines(number_line: &mut Vec<[f64; 3]>, line2: Vec<[f64; 3]>) {
    // println!("{:?}--{:?}", number_line, line2);
    for [start, count, end] in line2 {
        incrament_range_by(number_line, start, end, count);
    }
    merge_same_counts_cleanup(number_line);
}
fn incrament_range_by(number_line: &mut Vec<[f64; 3]>, lhs: f64, rhs: f64, by: f64) {
    new_node(number_line, lhs);
    new_node(number_line, rhs);
    number_line.iter_mut().for_each(|[start, count, end]| {
        // println!("[({})-({})]\t{:?}: {:?}, {:?}",lhs, rhs, [&start, &count, &end], lhs <= *start , *end <= rhs);
        if lhs <= *start && *end <= rhs {
            *count += by;
        }
    });
}
fn merge_same_counts_cleanup(number_line: &mut Vec<[f64; 3]>) {
    let mut fixed_number_line: Vec<[f64; 3]> = Vec::new();
    fixed_number_line.push(number_line[0]);
    for &[new_start, new_count, new_end] in number_line.iter() {
        let current_seg = fixed_number_line[fixed_number_line.len() - 1];
        if current_seg[1] == new_count {
            fixed_number_line.last_mut().unwrap()[2] = new_end;
        } else if current_seg[2] == new_end {
            fixed_number_line.last_mut().unwrap()[1] += new_count
        } else {
            fixed_number_line.push([new_start, new_count, new_end]);
        }
    }
    *number_line = fixed_number_line;
}
fn new_node(number_line: &mut Vec<[f64; 3]>, node: f64) {
    if let Some(segment_cut_pos) = number_line
        .iter()
        .position(|&[start, _, end]| start < node && node < end)
    {
        let segment_cut = number_line[segment_cut_pos];
        let [start, count, end] = segment_cut;
        number_line[segment_cut_pos] = [node, count, end];
        number_line.insert(segment_cut_pos, [start, count, node]);
    }
}
// fn print_number_line(number_line: &Vec<[f64; 3]>) {
//     for seg in number_line.iter() {
//         print!("({})-{}-", seg[0], seg[1])
//     }
//     print!("({})", number_line[number_line.len()-1][2]);
//     println!();
// }
