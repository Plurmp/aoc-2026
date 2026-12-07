use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::File,
    io::Write,
};

use miette::{miette, IntoDiagnostic};

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut edges: HashMap<u16, Vec<u16>> = HashMap::new();
    for line in input.lines() {
        let split_line = line.split('-').collect::<Vec<_>>();
        let source = split_line[0];
        let dests = split_line[1];
        let source = source.parse::<u16>().into_diagnostic()?;
        let dests = dests.split(',').map(|dest| dest.parse::<u16>());
        for dest in dests {
            let dest = dest.into_diagnostic()?;
            edges.entry(source).or_default().push(dest);
            edges.entry(dest).or_default().push(source);
        }
    }

    let mut file = File::create("graph.dot").into_diagnostic()?;
    writeln!(
        file,
        "graph Grid {{
  1 [style=filled,fillcolor=red]
  2 [style=filled,fillcolor=green]
  3 [style=filled,fillcolor=blue]
  2026 [style=filled,fillcolor=magenta]"
    )
    .into_diagnostic()?;
    for (source, dests) in &edges {
        for dest in dests {
            writeln!(file, "  {source} -- {dest}").into_diagnostic()?;
        }
    }
    writeln!(file, "}}").into_diagnostic()?;

    let corners: Vec<_> = edges
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .collect();
    let side_len = (edges.iter().filter(|(_, v)| v.len() == 3).count() / 4 + 2) as u16;
    // dbg!(side_len);

    let center = corners
        .iter()
        .map(|corner| {
            let mut id_to_corner_distance: HashMap<u16, u16> = HashMap::new();
            let mut queue = VecDeque::from([(*corner, 0u16)]);
            while let Some((next_id, distance)) = queue.pop_front() {
                let next_distance = distance + 1;
                if next_distance > side_len {
                    continue;
                }
                let Some(dests) = edges.get(&next_id) else {
                    continue;
                };
                // dbg!(dests);
                // dbg!(&id_to_corner_distance);
                for dest in dests {
                    if !id_to_corner_distance.contains_key(&dest) {
                        id_to_corner_distance.insert(*dest, next_distance);
                        queue.push_back((*dest, next_distance));
                    }
                }
            }
            // dbg!(&id_to_corner_distance);

            id_to_corner_distance
                .iter()
                .filter(|(k, v)| *v == &(side_len - 1) && !corners.contains(k))
                .map(|(k, _)| *k)
                .collect::<HashSet<_>>()
        })
        .reduce(|possible, next| possible.intersection(&next).copied().collect())
        .ok_or(miette!("could not find center"))?;
    // dbg!(&center);

    assert!(center.len() == 1);
    Ok(center.iter().next().unwrap().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!("6", process(input)?);
        Ok(())
    }
}
