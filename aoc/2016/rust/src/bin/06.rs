advent_of_code::solution!(6);

fn get_counters(input: &str) -> Vec<[u8; 26]> {
    let n = input.lines().next().expect("one line").len();
    let mut counters = vec![[0; 26]; n];
    let base = b'a' as usize;
    for line in input.lines() {
        for (idx, b) in line.bytes().enumerate() {
            counters[idx][b as usize - base] += 1;
        }
    }
    counters
}

// Part 1: ikerpcty (6.1µs @ 10000 samples)
pub fn part_one(input: &str) -> Option<String> {
    Some(
        get_counters(input)
            .iter()
            .map(|counter| {
                counter.iter().enumerate().fold(
                    (0, 0),
                    |acc, (idx, &v)| if v > acc.0 { (v, idx) } else { acc },
                )
            })
            .map(|(_count, idx)| (b'a' + idx as u8) as char)
            .collect::<String>(),
    )
}

// Part 2: uwpfaqrq (6.1µs @ 10000 samples)
pub fn part_two(input: &str) -> Option<String> {
    Some(
        get_counters(input)
            .iter()
            .map(|counter| {
                counter.iter().enumerate().filter(|&(_, &v)| v > 0).fold(
                    (u8::MAX, 0),
                    |acc, (idx, &v)| if v < acc.0 { (v, idx) } else { acc },
                )
            })
            .map(|(_count, idx)| (b'a' + idx as u8) as char)
            .collect::<String>(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("easter".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("advent".to_string()));
    }
}
