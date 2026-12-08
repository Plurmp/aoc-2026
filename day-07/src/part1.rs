use std::collections::HashMap;

use glam::IVec2;
use miette::miette;
use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, alpha1, line_ending, space1},
    combinator::opt,
    multi::fold_many0,
    sequence::{preceded, separated_pair, terminated},
    IResult, Parser,
};

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, instructions) = parse_instructions(input).expect("epic parse fail");

    Ok(recurse("SHOVEL", &instructions).map(|coord| format!("{},{}", coord.x, coord.y))?)
}

pub fn recurse<'a>(id: &'a str, instructions: &InstructionMap<'a>) -> miette::Result<IVec2> {
    let instruction = instructions
        .get(id)
        .ok_or(miette!("could not find id {id}"))?;
    Ok(match instruction {
        Instruction::At(loc) => *loc,
        Instruction::Relative(diff, other) => diff + recurse(other, instructions)?,
        Instruction::Between(a, b) => (recurse(a, instructions)? + recurse(b, instructions)?) / 2,
    })
}

#[derive(Debug, PartialEq, Eq)]
pub enum Instruction<'a> {
    At(IVec2),
    Relative(IVec2, &'a str),
    Between(&'a str, &'a str),
}

pub type InstructionMap<'a> = HashMap<&'a str, Instruction<'a>>;

pub fn parse_instructions<'a>(input: &'a str) -> IResult<&'a str, InstructionMap<'a>> {
    fold_many0(
        terminated(parse_instruction, opt(line_ending)),
        InstructionMap::new,
        |mut acc: InstructionMap, (id, instruction)| {
            acc.insert(id, instruction);
            acc
        },
    )
    .parse(input)
}

fn parse_instruction<'a>(input: &'a str) -> IResult<&'a str, (&'a str, Instruction<'a>)> {
    let (input, id) = terminated(alpha1, space1).parse(input)?;
    let (input, instruction): (&str, Instruction) = alt((
        preceded(
            tag("is at "),
            separated_pair(complete::i32, tag(","), complete::i32),
        )
        .map(|(x, y)| Instruction::At(IVec2::new(x, y))),
        preceded(
            tag("is between "),
            separated_pair(alpha1, tag(" and "), alpha1),
        )
        .map(|(a, b)| Instruction::Between(a, b)),
        preceded(
            tag("is "),
            separated_pair(
                separated_pair(complete::i32, tag(","), complete::i32),
                tag(" from "),
                alpha1,
            ),
        )
        .map(|((x, y), id)| Instruction::Relative(IVec2::new(x, y), id)),
    ))
    .parse(input)?;

    Ok((input, (id, instruction)))
}

#[cfg(test)]
mod tests {
    use miette::IntoDiagnostic;

    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        assert_eq!("10185,13797", process(input)?);
        Ok(())
    }

    #[test]
    fn test_parse() -> miette::Result<()> {
        assert_eq!(
            parse_instruction("A is at 10606,13707").into_diagnostic()?,
            ("", ("A", Instruction::At(IVec2::new(10606, 13707))))
        );

        assert_eq!(
            parse_instruction("B is +17,-161 from A").into_diagnostic()?,
            ("", ("B", Instruction::Relative(IVec2::new(17, -161), "A"))),
        );

        assert_eq!(
            parse_instruction("D is between E and B").into_diagnostic()?,
            ("", ("D", Instruction::Between("E", "B")))
        );

        assert_eq!(
            parse_instructions(
                "A is at 10606,13707
B is +17,-161 from A
D is between E and B"
            )
            .into_diagnostic()?,
            (
                "",
                HashMap::from([
                    ("A", Instruction::At(IVec2::new(10606, 13707))),
                    ("B", Instruction::Relative(IVec2::new(17, -161), "A")),
                    ("D", Instruction::Between("E", "B")),
                ])
            )
        );

        Ok(())
    }
}
