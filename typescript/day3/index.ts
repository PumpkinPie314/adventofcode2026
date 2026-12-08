const INPUT = await(Bun.file("./input/day3")).text();
// const INPUT = `#.###
// .##.#
// ##.##
// .#.#.
// .##.#
// `;

const lines = INPUT.trim().split('\n');
const forest_height = lines.length;
const forest_width = lines[0]!.length;

const forest: boolean[][] = lines.map(
  line => [...line].map(char => char === '#')
);

let num_squares = 0;

// for top left tree of forest:
for (const [y, line] of forest.entries()) {
  for (const [x, is_tree] of line.entries()) {
    if (!is_tree) continue;

    // for possible square size from 1 to (distance from closest wall)
    const distance_from_closest_wall = Math.min(
      forest_width - x,
      forest_height - y
    );

    for (let square_size = 1; square_size < distance_from_closest_wall; square_size++) {
      // check other 3 positions if there are trees there.
      const other_three_pos: [number, number][] = [
        [y + square_size, x],
        [y, x + square_size],
        [y + square_size, x + square_size],
      ];

      // if there are, add one
      if (other_three_pos.every(([y, x]) => forest[y]![x]!)) {
        num_squares++;
      }
    }
  }
}

console.log(`part 1: ${num_squares}`);

// for part 2, the first tree is on the top of the diamond.
// i will define a unique square by the slope on the top left edge. 
num_squares = 0
for (const [y, line] of forest.entries()) {
  for (const [x, is_tree] of line.entries()) {
    if (!is_tree) continue;
    // for possible slope
    for (let dy = 1; dy <= forest_height-y; dy++) {
      for (let dx = 0; dx <= x; dx++) {
        // no 1x1s
        if (dx == 0 && dy == 0) continue;
        // bounds check
        if (x-dx<0) continue;
        if (x+dy>=forest_width) continue;
        if (y+dy+dx>=forest_height) continue;
        
        // are the three trees?
        if (!forest[y+dy]![x-dx!]) continue;// left vertex
        if (!forest[y+dx]![x+dy]!) continue;// right vertex
        if (!forest[y+dy+dx]![x-dx+dy]!) continue;// bottom vertex
      
        // they are!
        num_squares++
      }
    }
  }
}
console.log(`part 2: ${num_squares}`);


//         print_trees([
//           [x, y],
//           [x-dx, y+dy],
//           [x+dy, y+dx],
//           [x-dx+dy, y+dy+dx],
//         ])
//         console.log('');
        

// function print_trees(trees: [number, number][]) {
//   const max_x = forest_height
//   const max_y = forest_width

//   for (let y = 0; y < max_y; y++) {
//     let line = '';
//     for (let x = 0; x < max_x; x++) {
//       line += trees.some(([tx, ty]) => tx === x && ty === y) ? '#' : '.';
//     }
//     console.log(line);
//   }
// }