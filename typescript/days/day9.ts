const INPUT = (await(Bun.file("./test/day9")).text()).trim();
const timer = setTimeout(() => {
  console.error("Time limit reached, exiting...");
  process.exit(1);
}, 2_000);
timer.unref()

const lines = INPUT.trim().split('\n');
const height = lines.length;
const width = lines[0]!.length;
const grid = [...lines.join("")];

let union_find: number[] = []
for (let i = 0; i < grid.length; i++) {
    union_find.push(i);
}
function find(pos: number) {
    if (union_find[pos]! == pos) {
        return pos;
    } else {
        return find(union_find[pos]!)
    }
}
function union(pos1: number, pos2: number) {
    union_find[pos2] = find(pos1);
}


const tiles = "#.|-F7LJ";
const deltas = [[], [], [-width, width], [-1, 1], [width, 1], [width, -1], [-width, 1], [-width, -1]]
const costs = [0, 0, 2, 3, 5, 7, 11, 13];

const goes_left = "-7J"
const goes_right = "-FL"
const goes_down = "|F7"
const goes_up = "|LJ"

const blocks_right = "|7J#"
const blocks_left = "|FL#"
const blocks_down = "-LJ#"
const blocks_up = "-F7#"
// part 1
let changed_flag = true
function place_determined_tiles() {
    while (changed_flag) {
        changed_flag = false;
        for (let pos = 0; pos < grid.length; pos++) {
            if (grid[pos] !== '.') continue;
            let options_pool = get_options_pool(pos);
            if (options_pool.length == 1) {
                grid[pos] = options_pool[0]!;
                changed_flag = true;
            }
        }
    }
}
place_determined_tiles();
let part1 = time_to_print(grid);
console.log(part1);
// part 2
// backtracking! :with recurssion
let locked_grid: string[] = [...grid];
backtrack([0, 1], grid) //start at the top left corner
let part2 = time_to_print(grid);
console.log(part2);


function backtrack(circuit_path: number[], grid: string[]): boolean {
    // take a step
    let pos = circuit_path[circuit_path.length - 1]!;
    let my_tile = grid[pos]!;
    let two_deltas = deltas[tiles.indexOf(my_tile)];
    let pointing_at = two_deltas?.map((x) => x + pos);
    let next_pos = pointing_at?.filter((x) => x !== circuit_path[circuit_path.length - 2]!)[0]!;
    // if (next_pos === undefined) return false; // dead end
    // base case: 
    if (next_pos === 0) {// made full loop!
        if (grid.includes(".")) return false;
        else return true;
    }
    let options_pool = get_options_pool(next_pos);
    if (locked_grid[next_pos] != '.') {
        options_pool = [locked_grid[next_pos]!]
    }
    circuit_path.push(next_pos);
    // branch!
    for (const option of options_pool) {
        grid[next_pos] = option;
        // console.log(`circuit_path: ${circuit_path}`);
        
        if (backtrack(circuit_path, grid)) return true;
        
    }
    // backtrack incorrect choices
    let bad_choice_pos = circuit_path.pop()!;
    // console.log(`backtracking: ${grid[bad_choice_pos]!} at ${bad_choice_pos}`);
    grid[bad_choice_pos] = locked_grid[bad_choice_pos]!;
    return false
}
function get_options_pool(pos: number): string[] {
    return [..."|-F7LJ"].filter((c) => {
        let out_of_bounds = (
            pos < width && goes_up.includes(c) ||
            pos >= grid.length - width && goes_down.includes(c) ||
            pos % width == 0 && goes_left.includes(c) ||
            pos % width == width - 1 && goes_right.includes(c)
        );
        let to_obstruction = (
            blocks_right.includes(grid[pos - 1]!) && goes_left.includes(c) ||
            blocks_left.includes(grid[pos + 1]!) && goes_right.includes(c) ||
            blocks_down.includes(grid[pos - width]!) && goes_up.includes(c) ||
            blocks_up.includes(grid[pos + width]!) && goes_down.includes(c)
        );
        let blocks_neighbor = (
            goes_left.includes(grid[pos + 1]!) && blocks_right.includes(c) ||
            goes_right.includes(grid[pos - 1]!) && blocks_left.includes(c) ||
            goes_up.includes(grid[pos + width]!) && blocks_down.includes(c) ||
            goes_down.includes(grid[pos - width]!) && blocks_up.includes(c)
        );
        return !(out_of_bounds || to_obstruction || blocks_neighbor)
    })
}

function time_to_print(grid: string[]): number {
    let line: string[] = []
    let total = 0;
    for (let pos = 0; pos < grid.length; pos++) {
        let position_factor = 1 + Math.floor(pos / width) + 1000 * (pos % width);
        let cost = costs[tiles.indexOf(grid[pos]!)]!
        total += position_factor * cost;
        if (pos % width == 0) {
            console.log(line.join(""));
            line = [];
        }
        line.push(grid[pos]!)
    }
    console.log(line.join(""));
    return total;
}