#![allow(clippy::similar_names)]

mod common;
mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
pub mod day09_2;
mod day10;
mod day10_2;
mod day11;
mod day12;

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

    // ==========================

    let input3 = include_str!("../inputs/day03.txt");

    let result31 = day03::part1(input3);
    println!("day 3, Part 1: {result31}");

    let result32 = day03::part2(input3);
    println!("day 3, Part 2: {result32}");

    // ==========================

    let input4 = include_str!("../inputs/day04.txt");

    let result41 = day04::part1(input4);
    println!("day 4, Part 1: {result41}");

    let result42 = day04::part2(input4);
    println!("day 4, Part 2: {result42}");

    // ==========================

    let input5 = include_str!("../inputs/day05.txt");

    let result51 = day05::part1(input5);
    println!("day 5, Part 1: {result51}");

    let result52 = day05::part2(input5);
    println!("day 5, Part 2: {result52}");

    // ==========================

    let input6 = include_str!("../inputs/day06.txt");

    let result61 = day06::part1(input6);
    println!("day 6, Part 1: {result61}");

    let result62 = day06::part2(input6);
    println!("day 6, Part 2: {result62}");

    // ==========================

    let input7 = include_str!("../inputs/day07.txt");

    let result71 = day07::part1(input7);
    println!("day 7, Part 1: {result71}");

    let result72 = day07::part2(input7);
    println!("day 7, Part 2: {result72}");

    // ==========================

    let seed = "tgvndjps";
    let start = 1404;
    let length = 16;

    let result81 = day08::part1(seed, start, length);
    println!("day 8, Part 1: {result81}");

    let result82 = day08::part2(seed, start + 100_000_000_000_000, length);
    println!("day 8, Part 2: {result82}");

    // ==========================

    let input9 = include_str!("../inputs/day09.txt");

    let result91 = day09::part1(input9);
    println!("day 9, Part 1: {result91}");

    let result92 = day09_2::part2(input9);
    println!("day 9, Part 2: {}", day09_2::print_time(&result92));

    // ==========================

    let input10 = include_str!("../inputs/day10.txt");

    let result101 = day10::part1(input10);
    println!("day 10, Part 1: {result101}");

    let result102 = day10_2::part2(input10);
    println!("day 10, Part 2: {result102}");

    // ==========================

    let input11 = include_str!("../inputs/day11.txt");

    let result111 = day11::part1(input11);
    println!("day 11, Part 1: {result111}");

    let result112 = day11::part2(input11);
    println!("day 11, Part 2: {result112}");

    // ==========================

    let input12 = include_str!("../inputs/day12.txt");

    let result121 = day12::part1(input12);
    println!("day 12, Part 1: {result121}");

    let result122 = day12::part2(input12);
    println!("day 12, Part 2: {result122}");
}
