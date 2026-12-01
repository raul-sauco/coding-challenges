use rustc_hash::FxHashMap;

advent_of_code::solution!(1);

fn parse(input: &str) -> FxHashMap<u32, usize> {
    input.lines().fold(FxHashMap::default(), |mut map, line| {
        *map.entry(line.parse().unwrap()).or_default() += 1;
        map
    })
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut maxs = [(0usize, 0u32); 3];

    for (v, c) in parse(input) {
        if c > maxs[0].0 {
            maxs[0] = (c, v);
            maxs.sort_unstable();
        }
    }

    Some(maxs.iter().map(|&(_, v)| v as u64).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut mins = [(usize::MAX, 0u32); 3];

    for (v, c) in parse(input) {
        if c < mins[2].0 {
            mins[2] = (c, v);
            mins.sort_unstable();
        }
    }

    Some(mins.iter().map(|&(_, v)| v as u64).product())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(
        "57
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
76",
        186276
    )]
    fn test_part_one(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part_one(input), Some(expected));
    }

    #[rstest]
    #[case(
        "57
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
76",
        193050
    )]
    fn test_part_two(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part_two(input), Some(expected));
    }
}
