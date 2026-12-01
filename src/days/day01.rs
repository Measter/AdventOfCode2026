use std::cmp::Reverse;

use aoc_lib::{Bench, BenchResult, Day, NoError, ParseResult, UserError, misc::Top};
use color_eyre::{Report, Result};

pub const DAY: Day = Day {
    day: 1,
    name: "Dusty Shed",
    part_1: run_part1,
    part_2: Some(run_part2),
    other: &[("Parse", run_parse)],
};

fn run_part1(input: &str, b: Bench) -> BenchResult {
    let data = parse(input).map_err(UserError)?;
    b.bench(|| Ok::<_, NoError>(part1(&data)))
}

fn run_part2(input: &str, b: Bench) -> BenchResult {
    let data = parse(input).map_err(UserError)?;
    b.bench(|| Ok::<_, NoError>(part2(&data)))
}

fn run_parse(input: &str, b: Bench) -> BenchResult {
    b.bench(|| {
        let data = parse(input).map_err(UserError)?;
        Ok::<_, Report>(ParseResult(data))
    })
}

fn parse(input: &str) -> Result<Vec<u16>> {
    let nums = input
        .trim()
        .lines()
        .map(|l| l.parse::<u16>())
        .collect::<Result<_, _>>()?;
    Ok(nums)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
struct Crate {
    count: u16,
    id: u16,
}

fn part1(data: &[u16]) -> u32 {
    let mut counts = [0u16; 1000];
    data.iter().for_each(|&n| counts[n as usize] += 1);

    let mut top = Top([Crate::default(); 3]);

    for (id, count) in counts.into_iter().enumerate() {
        top.push(Crate {
            count,
            id: id as u16,
        });
    }

    top.0.into_iter().map(|c| c.id as u32).product()
}

fn part2(data: &[u16]) -> u32 {
    let mut counts = [0u16; 1000];
    data.iter().for_each(|&n| counts[n as usize] += 1);

    let mut top = Top([Reverse(Crate {
        count: u16::MAX,
        id: 0,
    }); 3]);

    for (id, count) in counts.into_iter().enumerate() {
        if count == 0 {
            continue;
        }
        top.push(Reverse(Crate {
            count,
            id: id as u16,
        }));
    }

    top.0.into_iter().map(|c| c.0.id as u32).product()
}

#[cfg(test)]
mod tests {
    use super::*;
    use aoc_lib::Example;

    #[test]
    fn part1_test() {
        let data = aoc_lib::input(DAY.day)
            .example(Example::Part1, 1)
            .open()
            .unwrap();

        let parsed = parse(&data).unwrap();
        let expected = 186276;
        let actual = part1(&parsed);

        assert_eq!(expected, actual);
    }

    #[test]
    fn part2_test() {
        let data = aoc_lib::input(DAY.day)
            .example(Example::Part1, 1)
            .open()
            .unwrap();

        let parsed = parse(&data).unwrap();
        let expected = 193050;
        let actual = part2(&parsed);

        assert_eq!(expected, actual);
    }
}
