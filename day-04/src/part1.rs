use tracing::info;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    Ok(input
        .lines()
        .map(min_len_instruction)
        .sum::<usize>()
        .to_string())
}

pub fn min_len_instruction(barcode: &str) -> usize {
    // dbg!(barcode);
    let barcode = barcode.as_bytes();
    'outer: for end in 1..=barcode.len() {
        let mut pattern = barcode[0..end].to_owned();
        // dbg!((end, String::from_utf8(pattern.clone()).unwrap()));

        let pattern_indices = (0..end).into_iter().cycle();
        for (&c, pattern_idx) in barcode.iter().zip(pattern_indices) {
            // dbg!((c as char, pattern_idx));
            if c == b'?' {
                continue;
            }
            let pattern_char = pattern[pattern_idx];
            if pattern_char == b'?' {
                pattern[pattern_idx] = c;
                // println!("changed {pattern_idx} to {}", c as char);
                continue;
            }
            if pattern_char != c {
                continue 'outer;
            }
        }

        return end;
    }

    barcode.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!("16", process(input)?);
        Ok(())
    }

    #[test]
    fn test_blank_rv() -> miette::Result<()> {
        assert_eq!("2", process("?rv")?);
        Ok(())
    }
}
