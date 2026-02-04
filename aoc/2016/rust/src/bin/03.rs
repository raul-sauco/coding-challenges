use itertools::Itertools;

advent_of_code::solution!(3);

#[derive(Debug)]
struct Triangle {
    // This is the longest side
    a: u64,
    b: u64,
    c: u64,
}

impl Triangle {
    fn is_valid(&self) -> bool {
        self.a < self.b + self.c
    }
}

fn parse(input: &str) -> Vec<Triangle> {
    input
        .lines()
        .map(|line| {
            let mut nums: Vec<u64> = line
                .split_ascii_whitespace()
                .map(|num| num.parse::<u64>().expect("a good u64 parse for"))
                .collect();
            nums.sort();
            Triangle {
                a: nums[2],
                b: nums[1],
                c: nums[0],
            }
        })
        .collect()
}

// Parse triangles vertically
fn vert_parse(input: &str) -> Vec<Triangle> {
    // if !input.lines().count().is_multiple_of(3) {
    //     panic!("lines not multiple of 3");
    // }
    input
        .lines()
        .map(|line| {
            line.split_ascii_whitespace()
                .map(|num| num.parse::<u64>().expect("a good u64 parse for"))
                .collect::<Vec<_>>()
        })
        .tuples()
        .flat_map(|(x, y, z)| {
            (0..=2).map(move |i| {
                let mut nums = [x[i], y[i], z[i]];
                nums.sort();
                Triangle {
                    a: nums[2],
                    b: nums[1],
                    c: nums[0],
                }
            })
        })
        .collect::<Vec<_>>()
}

// Part 1: 982 (74.4µs @ 10000 samples)
pub fn part_one(input: &str) -> Option<usize> {
    Some(parse(input).iter().filter(|t| t.is_valid()).count())
}

// Part 2: 1826 (99.4µs @ 10000 samples)
pub fn part_two(input: &str) -> Option<usize> {
    Some(vert_parse(input).iter().filter(|t| t.is_valid()).count())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("5 10 25", 0)]
    fn test_part_one(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part_one(input), Some(expected));
    }

    #[rstest]
    #[case(
        "101 301 501
102 302 502
103 303 503
201 401 601
202 402 602
203 403 603",
        6
    )]
    fn test_part_two(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part_two(input), Some(expected));
    }
}
