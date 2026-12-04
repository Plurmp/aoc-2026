use itertools::Itertools;

use crate::part1::min_len_instruction;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    Ok(min_len_instruction(&input.split_whitespace().join("")).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        assert_eq!("16", process(input)?);
        Ok(())
    }
}
