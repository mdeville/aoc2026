use std::collections::{BinaryHeap, HashMap};

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        input
            .split_whitespace()
            .map(|n| n.parse::<u64>().unwrap())
            .fold(HashMap::<u64, u64>::new(), |mut acc, n| {
                acc.entry(n).and_modify(|e| *e += 1).or_default();
                acc
            })
            .into_iter()
            .map(|(n, count)| (count, n))
            .collect::<BinaryHeap<_>>()
            .into_iter()
            .take(3)
            .map(|(_, n)| n)
            .reduce(|acc, n| acc * n)
            .unwrap(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
