const INPUT = (await(Bun.file("./input/day9")).text()).trim();
const timer = setTimeout(() => {
  console.error("Time limit reached, exiting...");
  process.exit(1);
}, 2_000);
timer.unref()

const lines = INPUT.trim().split('\n');
const height = lines.length;
const width = lines[0]!.length;
let grid = [...lines.join("")];

const tiles = "#.|-F7LJ";
const deltas: number[][] = [[], [], [-width, width], [-1, 1], [width, 1], [width, -1], [-width, 1], [-width, -1]]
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
let part = 1;
let changed_flag = true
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
let part1 = time_to_print(grid);
console.log(part1);

// part 2
part = 2;
let union_find: number[] = grid.map((_, i) => i);
function union(pos1: number, pos2: number) {
    union_find[find(pos2)] = find(pos1);
}
function find(pos: number): number {
    if (union_find[pos]! == pos) {
        return pos;
    } else {
        union_find[pos] = find(union_find[pos]!);
        return union_find[pos]!
    }
}
let number_of_unkown_tiles = 0;
for (const ch of grid) {
    if (ch == '.') number_of_unkown_tiles ++
}
let bad_guesses = new Set<string> // pos, tile, depth_of_guess_stack
function guess_to_key(guess: [number, string, number]): string {
    let [pos, tile, depth] = guess;
    return `${pos} ${tile} ${depth}`
}
let guess_stack: [number, string, number[]][] = []
do_everything_that_must_be_done_that_way()
rebuild_union_find();
let i = 0
while (number_of_unkown_tiles > 0) {
    
    i++
    let guessed_pos: number = -1;
    let is_dead_end = false;
    for (let pos = 0; pos < grid.length; pos++) {
        if (grid[pos] != '.') continue;
        let num_options = get_options_pool(pos).length
        if (num_options == 0) {
            is_dead_end = true
            break;
        }
        if (num_options > 1 && guessed_pos == -1)  {
            // if all of the unknown tile's have no options, then guessed_pos will say -1
            guessed_pos = pos;
        }
    }
    if (is_dead_end || guessed_pos == -1) {
        // bad guess, backtrack !
        let [bad_pos, bad_tile, bad_consequences] = guess_stack.pop()!;
        let depth = guess_stack.length + 1;
        bad_guesses.add(guess_to_key([bad_pos, bad_tile, depth]))
        for (const bad_guess of bad_guesses) {
            // a guess marked bad going down one route, might be ok after backtracking and comming back
            if (Number(bad_guess.split(" ")[2]) > depth) bad_guesses.delete(bad_guess);
        }
        for (const pos of bad_consequences) {
            grid[pos] = '.'
            number_of_unkown_tiles ++
        }
        rebuild_union_find();
        // now that we have more information from a bad guess, there might be more things that must be done:
        let new_info_from_bad_guess = do_everything_that_must_be_done_that_way();
        if (guess_stack.length > 0) {
            guess_stack[guess_stack.length - 1]![2].push(...new_info_from_bad_guess);
        }
        continue;
    }
    // continue on this guessing - line
    let guessed_tile = get_options_pool(guessed_pos)[0]!; // guesses first option
    guess_stack.push([guessed_pos, guessed_tile, []])
    // place that tile and all consequent options
    let consequent_tiles = do_everything_that_must_be_done_that_way();
    guess_stack[guess_stack.length-1]![2] = consequent_tiles;
}

let part2 = time_to_print(grid);
// debug_union_find(grid);
console.log(part2);



function do_everything_that_must_be_done_that_way(): number[] {
    changed_flag = true;
    let changed_positions: number[] = []
    while (changed_flag) {
        changed_flag = false;
        for (let pos = 0; pos < grid.length; pos++) {
            if (grid[pos] !== '.') continue;
            let options_pool = get_options_pool(pos);
            if (options_pool.length == 1) {
                grid[pos] = options_pool[0]!;
                changed_positions.push(pos)
                calculate_union_find_for_pos(pos)
                number_of_unkown_tiles --
                // console.log(number_of_unkown_tiles);
                
                changed_flag = true;
            }
        }
    }
    return changed_positions;
}

function calculate_union_find_for_pos(pos: number) {
    if (grid[pos] == '.') return;
    for (const dir of deltas[tiles.indexOf(grid[pos]!)!]!) {
        if (grid[pos+dir]! == '.') continue;
        union(pos, pos+dir)
    }
}
function rebuild_union_find() {
    for (let pos = 0; pos < union_find.length; pos++) union_find[pos] = pos;
    for (let pos = 0; pos < grid.length; pos++) calculate_union_find_for_pos(pos)
}


function get_options_pool(pos: number): string[] {
    if (part == 2 && guess_stack.length > 0) {
        let [guess_pos, guess_tile, stack_size] = guess_stack[guess_stack.length-1]!;
        if (pos == guess_pos) return [guess_tile];
    }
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
        let connected_dir: number[] = deltas[tiles.indexOf(c)!]!;
        let makes_loop = part == 2 && (
            find(pos + connected_dir[0]!) == find(pos + connected_dir[1]!)
            && !(number_of_unkown_tiles==1)
        )
        let was_bad_guess = part == 2 && (
            bad_guesses.has(guess_to_key([pos, c, guess_stack.length+1]))
        )
        return !(out_of_bounds || to_obstruction || blocks_neighbor || makes_loop || was_bad_guess)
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

function debug_union_find(grid: string[]) {
    let line: number[] = []
    for (let pos = 0; pos < grid.length; pos++) {
        if (pos % width == 0) {
            console.log(line.join(" "));
            line = [];
        }
        line.push(find(pos))
    }
    console.log(line.join(" "));
}