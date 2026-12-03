use std::collections::HashSet;

use miette::miette;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let w = input.lines().next().ok_or(miette!("empty input"))?.len();

    let trees: HashSet<(usize, usize)> = input
        .lines()
        .enumerate()
        .flat_map(|(r, line)| {
            line.chars()
                .enumerate()
                .flat_map(move |(c, space)| (space == '#').then_some((r, c)))
        })
        .collect();

    let mut squares = 0;
    for &(r, c) in &trees {
        for side_len in 1..(w - c) {
            if trees.contains(&(r, c + side_len))
                && trees.contains(&(r + side_len, c))
                && trees.contains(&(r + side_len, c + side_len))
            {
                squares += 1;
            }
        }
    }

    Ok(squares.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        assert_eq!(
            "1",
            process(
                "#...#
.....
.....
.....
#...#"
            )?
        );
        assert_eq!(
            "2",
            process(
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
            )?
        );
        assert_eq!(
            "5",
            process(
                "#.#.#
.....
#.#.#
.....
#.#.#"
            )?
        );
        assert_eq!(
            "30",
            process(
                "#####
#####
#####
#####
#####"
            )?
        );
        Ok(())
    }
}
