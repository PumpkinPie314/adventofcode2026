const INPUT = (await (Bun.file("./input/day4")).text()).trim();
// const INPUT = `rgbrgbrgbr
// ?rv
// o??v???y
// ??bg?v??
// ??b?????
// ???
// `
const barcodes = INPUT.split('\n');
let total_instructions_sum = 0;
for (const barcode of barcodes) {
    total_instructions_sum += instructions_needed_for(barcode);
}
console.log(total_instructions_sum);// part one
console.log(instructions_needed_for(barcodes.join(''))); // part two

function instructions_needed_for(barcode: string): number {
    // backtracking!
    let instructions_guess = ['?'];
    for (let i = 0; i < barcode.length; i++) {
        if (barcode[i] == '?') continue;
        const j = i % instructions_guess.length;
        if (instructions_guess[j] == '?') instructions_guess[j] = barcode[i]!;
        if (instructions_guess[j] !== barcode[i]) {
            // contradiction! need more instrucions
            instructions_guess = Array(instructions_guess.length + 1).fill('?');
            i = -1; // from the top!
            continue;
        }
    }
    // console.log(instructions_guess);
    return instructions_guess.length
}
