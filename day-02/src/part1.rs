use itertools::Itertools;
use miette::miette;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let input = String::from("r") + input.trim();

    Ok(get_program_distance(&input)?.to_string())
}

pub fn get_program_distance(input: &str) -> miette::Result<i32> {
    Ok(input
        .chars()
        .tuple_windows()
        .map(|(a, b)| distance_to_next_color(a, b))
        .collect::<miette::Result<Vec<i32>>>()?
        .into_iter()
        .sum())
}

fn distance_to_next_color(a: char, b: char) -> miette::Result<i32> {
    let mut diff = color_to_i32(b)? - color_to_i32(a)?;
    if diff <= 0 {
        diff += 6;
    }

    Ok(diff)
}

fn color_to_i32(c: char) -> miette::Result<i32> {
    match c {
        'r' => Ok(0),
        'o' => Ok(1),
        'y' => Ok(2),
        'g' => Ok(3),
        'b' => Ok(4),
        'v' => Ok(5),
        _ => Err(miette!("invalid color: {c:?}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "obbvb";
        assert_eq!("16", process(input)?);
        assert_eq!("11", process("roygbv")?);
        assert_eq!("30", process("vbgyor")?);
        assert_eq!("35", process("vvvvvv")?);
        Ok(())
    }
}
