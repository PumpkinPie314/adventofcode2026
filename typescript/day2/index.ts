const INPUT = Bun.file("./input/day2");
const PROGRAM = await INPUT.text()
// const PROGRAM: string = "obbvb";

const COLORS = new Map([
    ["r", 6],
    ["o", 1],
    ["y", 2],
    ["g", 3],
    ["b", 4],
    ["v", 5],
]);
// part 1
function distance_to_next_color_from_position(
    next_color: number, current_position: number
) {
    let current_color = current_position % 6;
    if (current_color < next_color) {
        return next_color - current_color
    } else {
        return next_color - current_color + 6
    }
}
function part1(program: string): number{
    let distance_traveled = 0;
    for (const instruction of program) {
        distance_traveled += distance_to_next_color_from_position(COLORS.get(instruction)!, distance_traveled);
    }
    return distance_traveled;
}
console.log(part1(PROGRAM));

// part 2

function part2(PROGRAM: string):number {
    let optimal_arranged_program : string = [...PROGRAM]
        .sort((a, b) => COLORS.get(b)! - COLORS.get(a)!)
        .join('')    
    return part1(optimal_arranged_program)
}

console.log(part2(PROGRAM));
