use glam::IVec2;
use itertools::Itertools;
use miette::miette;
use std::{collections::HashSet, ops::Sub};

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let w = input.lines().next().ok_or(miette!("empty input"))?.len();

    let trees = input
        .lines()
        .enumerate()
        .flat_map(|(r, line)| {
            line.chars().enumerate().flat_map(move |(c, space)| {
                (space == '#').then_some(IVec2::new(r as i32, c as i32))
            })
        })
        .collect::<HashSet<IVec2>>();

    let mut squares: HashSet<[IVec2; 4]> = HashSet::new();
    for [&a, &b] in trees.iter().array_combinations() {
        let side_vector = b - a;
        let side_vector_rotated = side_vector.perp();
        let c = a + side_vector_rotated;
        let d = b + side_vector_rotated;
        // dbg!((a, b, c, d), (side_vector, side_vector_rotated));
        if trees.contains(&c) && trees.contains(&d) {
            let mut sorted_square = [a, b, c, d];
            sorted_square.sort_by_key(|v| v.to_array());
            squares.insert(sorted_square);
        }
    }

    Ok(squares.len().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        assert_eq!(
            "1",
            process(
                ".#...
....#
.....
#....
...#."
            )?
        );
        assert_eq!(
            "6",
            process(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            )?
        );
        assert_eq!(
            "5",
            process(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            )?
        );
        assert_eq!(
            "196",
            process(
                "#######
#######
#######
#######
#######
#######
#######
"
            )?
        );
        Ok(())
    }
}
