use std::io;

fn part1() {
    let input = io::read_to_string(io::stdin()).unwrap();

    let colors = "roygbv";

    let mut pos = 0;
    let mut answer = 0;

    for c in input.trim().chars() {
        let next = colors.find(c).unwrap() as i32;

        let mut distance = (next - pos + 6) % 6;

        if distance == 0 {
            distance = 6;
        }

        answer += distance;
        pos = next;
    }

    println!("{answer}");
}

fn part2() {
    let input = io::read_to_string(io::stdin()).unwrap();

    let colors = "roygbv";
    let mut counts = [0; 6];
    let mut pos = 0;
    let mut answer = 0;

    for c in input.trim().chars() {
        counts[colors.find(c).unwrap()] += 1;
    }

    for _ in 0..input.trim().len() {
        for distance in (1..=6).rev() {
            let next = (pos + distance) % 6;

            if counts[next] == 0 {
                continue;
            }

            counts[next] -= 1;
            answer += distance;
            pos = next;

            break;
        }
    }

    println!("{answer}");
}

fn main() {
    // part1();
    part2();
}
