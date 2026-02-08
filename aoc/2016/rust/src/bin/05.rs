use md5::{Digest, Md5};

advent_of_code::solution!(5);

// Part 1: 4543c154 (1.0s @ 10 samples)
pub fn part_one(input: &str) -> Option<String> {
    let input = input.trim();
    let mut res = String::with_capacity(8);
    let mut i = 0;
    let mut base = Md5::new();
    base.update(input);
    while res.len() < 8 {
        let mut hasher = base.clone();
        hasher.update(i.to_string().as_bytes());
        let result = hasher.finalize();
        if result[0] == 0 && result[1] == 0 && result[2] < 16 {
            res.push(std::char::from_digit(result[2] as u32, 16).unwrap());
        }
        i += 1;
    }
    Some(res)
}

// Part 2: 1050cbbd (2.7s @ 10 samples)
pub fn part_two(input: &str) -> Option<String> {
    let input = input.trim();
    let mut res = ['x'; 8];
    let (mut i, mut found) = (0, 0);
    let mut base = Md5::new();
    base.update(input);
    while found < 8 {
        let mut hasher = base.clone();
        hasher.update(i.to_string().as_bytes());
        let result = hasher.finalize();
        if result[0] == 0 && result[1] == 0 && result[2] < 16 {
            let pos = result[2];
            if pos < 8 && res[pos as usize] == 'x' {
                res[pos as usize] = std::char::from_digit((result[3] >> 4) as u32, 16).unwrap();
                // println!("{:x} > {:?}", result[3], res);
                found += 1;
            }
        }
        i += 1;
    }
    Some(res.iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("abc", "18f47a30")]
    fn test_part_one(#[case] input: &str, #[case] expected: String) {
        assert_eq!(part_one(input), Some(expected));
    }

    #[rstest]
    #[case("abc", "05ace8e3")]
    fn test_part_two(#[case] input: &str, #[case] expected: String) {
        assert_eq!(part_two(input), Some(expected));
    }
}
