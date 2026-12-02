mod common;
mod day01;
mod day02;

fn main() {
    let input1 = include_str!("../inputs/day01.txt");

    let result11 = day01::part1(input1);
    println!("day 1, Part 1: {result11}");

    let result12 = day01::part2(input1);
    println!("day 1, Part 2: {result12}");

    // ==========================

    let input2 = include_str!("../inputs/day02.txt");

    let result21 = day02::part1("roygbv", input2);
    println!("day 2, Part 1: {result21}");

    let result22 = day02::part2("roygbv", input2);
    println!("day 2, Part 2: {result22}");
}
