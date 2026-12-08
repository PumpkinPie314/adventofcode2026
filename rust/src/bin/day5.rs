use std::collections::{HashSet, VecDeque};

const INPUT: &str = include_str!("input/day5");

fn main() {
    let buttons: Vec<&str> = INPUT.trim().split_whitespace().collect();
    dbg!(part1(buttons.clone()));
    dbg!(part2(buttons));
}

fn apply_button(button: &str, display: &mut String){
    if button == "[bksp]" {
        display.pop();
        if display.len() == 0 {*display = "0".to_string()}
    } else if button == "[oct]" {
        let displayed_value: u32 = display.parse().unwrap();
        *display = format!("{displayed_value:o}") // the :o means octal
    } else if button.contains("->") {
        let chars: Vec<_> = button.chars().collect();
        let (a, b) = (chars[1], chars[4]);
        *display = display.replace(a, &b.to_string());
    } else if button.contains('/') {
        let displayed_value: u32 = display.parse().unwrap();
        let a = button.chars().skip(2).next().unwrap()
            .to_digit(10).unwrap();
        *display = format!("{}", displayed_value/a);
    } else if button.contains('*') {
        let displayed_value: u32 = display.parse().unwrap();
        let a = button.chars().nth(2).unwrap()
            .to_digit(10).unwrap();
        *display = format!("{}", displayed_value*a);
    } else {
        if display == "0" {*display = "".to_string()};
        let a = button.chars().nth(1).unwrap();
        display.push(a);
    }
}
fn part1(buttons: Vec<&str>) -> i32 {
    let mut reachable_nums: HashSet<String> = HashSet::new();
    for &first in &buttons {
        for &second in &buttons {
            for &third in &buttons {
                let mut display = "0".to_string();
                apply_button(first, &mut display);   
                apply_button(second, &mut display);   
                apply_button(third, &mut display);   
                if reachable_nums.contains(&display) {continue};
                // println!("{}: {} {} {}", display, first, second, third);
                reachable_nums.insert(display.clone());
            }
        }
    }
    let part1: i32 = reachable_nums.iter()
        .map(|x|x.parse::<i32>().unwrap())
        .sum();
    return part1;
}
fn part2(buttons: Vec<&str>) -> i32 {
    let mut reachable_nums: HashSet<String> = HashSet::new();
    let mut unexhausted: VecDeque<_> = reachable_nums.clone().into_iter().collect();
    // unexhausted are display states that we have descovered,
    // but don't yet know if pressing more buttons from that will reveil more
    loop {
        let unexhausted_state = unexhausted.pop_front();
        if unexhausted_state.is_none() {break;}
        let unexhausted_state = unexhausted_state.unwrap();
        for &button in &buttons {
            let mut new_state = unexhausted_state.clone();
            apply_button(button, &mut new_state);
            if new_state.chars().count() > 4 {continue;}// fancy microwave can't handle this
            if reachable_nums.contains(&new_state) {continue;}// not even new smh
            unexhausted.push_back(new_state.clone());
            reachable_nums.insert(new_state);
        }
    }
    let part2: i32 = reachable_nums.iter()
        .map(|x|x.parse::<i32>().unwrap())
        .sum();
    return part2;
}