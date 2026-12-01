use itertools::Itertools;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let ids_counts = input
        .lines()
        .map(|line| line.parse::<u32>().expect("line should be a number"))
        .counts();

    // dbg!(&ids_counts);

    let top_three: Vec<_> = ids_counts
        .into_iter()
        .map(|(k, v)| (v, k))
        .sorted_by(|a, b| b.cmp(&a))
        .take(3)
        .map(|(_, k)| k)
        .collect();
    // dbg!(&top_three);

    Ok(top_three.into_iter().product::<u32>().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!("186276", process(input)?);
        Ok(())
    }
}
