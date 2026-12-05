use std::collections::{HashSet, VecDeque};

use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, space0},
    multi::separated_list0,
    sequence::{delimited, preceded, separated_pair},
    IResult, Parser,
};

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, ops) = parse_ops(input).expect("invalid input");
    let mut prev = HashSet::new();

    let mut queue = VecDeque::from([Microwave::new()]);

    while let Some(next) = queue.pop_front() {
        for op in &ops {
            let mut m = next.clone();
            m.input(op);
            if prev.insert(m.0) {
                queue.push_back(m);
            }
        }
    }

    Ok(prev.into_iter().sum::<i32>().to_string())
}

#[derive(Clone)]
struct Microwave(i32);

impl Microwave {
    fn new() -> Self {
        Microwave(0)
    }

    fn input(&mut self, op: &Op) {
        let next = match op {
            Op::Append(a) => self.0 * 10 + a,
            Op::Mult(m) => self.0 * m,
            Op::Div(d) => self.0 / d,
            Op::Replace(from, to) => self
                .0
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Op::Oct => format!("{:o}", self.0).parse().unwrap(),
            Op::Bksp => self.0 / 10,
        };
        if next <= 9999 {
            self.0 = next;
        };
    }
}

enum Op {
    Append(i32),
    Mult(i32),
    Div(i32),
    Replace(i32, i32),
    Oct,
    Bksp,
}

fn parse_ops(input: &str) -> IResult<&str, Vec<Op>> {
    separated_list0(space0, parse_op).parse(input)
}

fn parse_op(input: &str) -> IResult<&str, Op> {
    delimited(
        tag("["),
        alt((
            separated_pair(complete::i32, tag("->"), complete::i32)
                .map(|(from, to)| Op::Replace(from, to)),
            complete::i32.map(Op::Append),
            preceded(tag("*"), complete::i32).map(|a| Op::Mult(a)),
            preceded(tag("/"), complete::i32).map(|a| Op::Div(a)),
            tag("oct").map(|_| Op::Oct),
            tag("bksp").map(|_| Op::Bksp),
        )),
        tag("]"),
    )
    .parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!("4268", process(input)?);
        Ok(())
    }
}
