use crate::part1;
use std::collections::HashMap;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut counts = HashMap::from([('r', 1usize)]);
    for c in input.chars() {
        *counts.entry(c).or_default() += 1;
    }

    let mut rearranged = String::new();
    if let Some(count) = counts.get(&'r') {
        rearranged.push_str(&"r".repeat(*count))
    }
    if let Some(count) = counts.get(&'v') {
        rearranged.push_str(&"v".repeat(*count))
    }
    if let Some(count) = counts.get(&'b') {
        rearranged.push_str(&"b".repeat(*count))
    }
    if let Some(count) = counts.get(&'g') {
        rearranged.push_str(&"g".repeat(*count))
    }
    if let Some(count) = counts.get(&'y') {
        rearranged.push_str(&"y".repeat(*count))
    }
    if let Some(count) = counts.get(&'o') {
        rearranged.push_str(&"o".repeat(*count))
    }

    Ok(part1::get_program_distance(&rearranged)?.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "rybryb";
        assert_eq!("32", process(input)?);
        Ok(())
    }
}
