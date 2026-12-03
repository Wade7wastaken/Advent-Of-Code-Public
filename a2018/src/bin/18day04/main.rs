use lib::itertools::Itertools;

fn main() {
    let input = include_str!("./input.txt").trim();
    println!("{}", part1(input));
    // println!("{}", part2(input));
}

struct Timestamp {
    guard: u32,
    action: bool,
    time: u32,
    day: u32,
    month: u32,
    year: u32,
}

fn part1(input: &str) -> u32 {
    let mut cur_guard = 0;
    let timestamps = input.lines().flat_map(|l| {
        let (time, action) = l.split_once("[ ").unwrap();
        if let Some(guard_id) = action.strip_prefix("Guard #") {
            cur_guard = guard_id
                .split_ascii_whitespace()
                .next()
                .unwrap()
                .parse()
                .unwrap();
            None
        } else {
            let (date, time) = time
                .strip_prefix(']')
                .unwrap()
                .split_ascii_whitespace()
                .collect_tuple()
                .unwrap();
            let (_, minutes) = time.split_once(':').unwrap();
            let (year, month, day) = date
                .split('-')
                .map(|n| n.parse().unwrap())
                .collect_tuple()
                .unwrap();
            Some(Timestamp {
                guard: cur_guard,
                action: action.starts_with('f'),
                time: minutes.parse().unwrap(),
                day,
                month,
                year,
            })
        }
    }).collect_vec();

    4
}

fn part2(input: &str) -> u32 {
    todo!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day() {
        let input = include_str!("./input.txt").trim();
        // assert_eq!(part1(input), todo!());
        // assert_eq!(part2(input), todo!());
    }
}
