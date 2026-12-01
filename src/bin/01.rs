use std::collections::{BinaryHeap, HashMap};

advent_of_code::solution!(1);

// From least to most frequent.
// Since the puzzle doesn't say what to do if two numbers have the same frequency, assume it's unique.
fn compute_sorted_frequency(input: &str) -> Vec<(u64, u64)> {
    input
        .lines()
        .map(|n| n.parse::<u64>().unwrap())
        .fold(HashMap::<_, u64>::new(), |mut acc, n| {
            acc.entry(n).and_modify(|e| *e += 1).or_default();
            acc
        })
        .into_iter()
        .map(|(n, count)| (count, n))
        .collect::<BinaryHeap<_>>()
        .into_sorted_vec()
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        compute_sorted_frequency(input)
            .into_iter()
            .rev()
            .map(|t| t.1)
            .take(3)
            .product(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(
        compute_sorted_frequency(input)
            .into_iter()
            .map(|t| t.1)
            .take(3)
            .product(),
    )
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
        assert_eq!(result, Some(193050));
    }
}
