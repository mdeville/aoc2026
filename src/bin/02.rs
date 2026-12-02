advent_of_code::solution!(2);

fn parse_input(input: &str) -> impl Iterator<Item = i32> {
    input.trim_end().chars().map(|c| match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    })
}

fn walk_distance(prog: impl Iterator<Item = i32>) -> u64 {
    prog.fold((0, 0), |(current_pos, total_distance), next_pos| {
        (
            next_pos,
            total_distance
                + if current_pos == next_pos {
                    6
                } else {
                    (next_pos - current_pos).rem_euclid(6)
                },
        )
    })
    .1 as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(walk_distance(parse_input(input)))
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut prog_count = parse_input(input).fold([0; 6], |mut count, pos| {
        count[pos as usize] += 1;
        count
    });

    fn furthest_point_index(prog_count: &[usize], current_pos: usize) -> Option<usize> {
        (1..6)
            .map(|offset| (current_pos as i32 - offset).rem_euclid(6) as usize)
            .filter(|index| prog_count[*index] > 0)
            .next()
    }

    let mut new_prog = Vec::with_capacity(input.len());
    let mut current_pos = 0;
    new_prog.extend(std::iter::repeat(0).take(prog_count[0]));
    while let Some(next_index) = furthest_point_index(&prog_count, current_pos) {
        new_prog.extend(std::iter::repeat(next_index as i32).take(prog_count[next_index]));
        prog_count[current_pos] = 0;
        current_pos = next_index;
    }
    Some(walk_distance(new_prog.into_iter()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(16));

        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(11));

        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(30));

        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 5,
        ));
        assert_eq!(result, Some(32));

        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 6,
        ));
        assert_eq!(result, Some(33));

        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 7,
        ));
        assert_eq!(result, Some(55));

        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 8,
        ));
        assert_eq!(result, Some(103));
    }
}
