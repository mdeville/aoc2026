advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let grid = input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let grid_size = grid.len();
    Some(
        (0..grid_size)
            // Generate all permutatations of grid indexes
            .flat_map(|i| (0..grid_size).map(move |j| (i, j)))
            // Find the top-left tree
            .filter(|(i, j)| grid[*i][*j])
            // Find the top-right tree
            // Early stop as soon as it's impossible to contruct a square within grid bounds
            .flat_map(|(i, j)| (j + 1..grid_size.max(grid_size - i)).map(move |k| (i, j, k)))
            .filter(|(i, _, k)| grid[*i][*k])
            // Using the distance between top-left to top-right tree, check if bottom left and bottom right exist
            .filter(|(i, j, k)| {
                let square_size = k - j;
                grid.get(i + square_size).is_some_and(|bottom_line| {
                    bottom_line[*j] && bottom_line.get(j + square_size) == Some(&true)
                })
            })
            .count() as u64,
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
        // 1 square
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(1));
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(1));
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(1));
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(1));

        // 2 squares
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 5,
        ));
        assert_eq!(result, Some(2));
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 6,
        ));
        assert_eq!(result, Some(2));
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 7,
        ));
        assert_eq!(result, Some(2));
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 8,
        ));
        assert_eq!(result, Some(2));

        // 5 squares
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 9,
        ));
        assert_eq!(result, Some(5));

        // 30 squares
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 10,
        ));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
