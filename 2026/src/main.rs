mod day01;

fn main() {
    let input = include_str!("../inputs/day01.txt");

    let result1 = day01::part1(input);
    println!("Part 1: {}", result1);

    let result2 = day01::part2(input);
    println!("Part 2: {}", result2);
}
