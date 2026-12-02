use std::{cmp::Reverse, collections::HashMap, io};

fn part1() {
    let input = io::read_to_string(io::stdin()).unwrap();

    let mut freqs = HashMap::<usize, usize>::new();
    for num in input.split_whitespace() {
        let num = num.parse::<usize>().unwrap();
        *freqs.entry(num).or_default() += 1;
    }

    let mut freqs: Vec<_> = freqs.into_iter().collect();
    freqs.sort_unstable_by_key(|&(num, count)| (Reverse(count), num));

    let result: usize = freqs.into_iter().take(3).map(|(num, _)| num).product();
    println!("{result}");
}

fn part2() {
    let input = io::read_to_string(io::stdin()).unwrap();

    let mut freqs = HashMap::<usize, usize>::new();
    for num in input.split_whitespace() {
        let num = num.parse::<usize>().unwrap();
        *freqs.entry(num).or_default() += 1;
    }

    let mut freqs: Vec<_> = freqs.into_iter().collect();
    freqs.sort_unstable_by_key(|&(num, count)| (count, num));

    let result: usize = freqs.into_iter().take(3).map(|(num, _)| num).product();
    println!("{result}");
}

fn main() {
    part2();
}
