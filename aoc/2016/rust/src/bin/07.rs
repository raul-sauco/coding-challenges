use rustc_hash::FxHashSet;

advent_of_code::solution!(7);

fn supports_tls(input: &str) -> bool {
    let mut cache: [Option<u8>; 3] = [None; 3];
    let mut depth = 0;
    let mut valid = false;
    for current in input.bytes() {
        if current == b'[' {
            cache = [None; 3];
            depth += 1;
        } else if current == b']' {
            cache = [None; 3];
            depth -= 1;
            if depth < 0 {
                panic!("expected well formed bracket groups");
            }
        } else {
            if let (Some(a), Some(b), Some(c)) = (cache[0], cache[1], cache[2])
                && current != c
                && current == a
                && b == c
            {
                // If we find a match inside brackets, the ip can never be valid
                if depth > 0 {
                    return false;
                } else {
                    // Valid unless we find a match inside brackets later
                    valid = true;
                }
            }
            cache = [cache[1], cache[2], Some(current)];
        }
    }
    valid
}

fn supports_ssl(input: &str) -> bool {
    let mut cache: [Option<u8>; 2] = [None; 2];
    let mut aba = FxHashSet::default();
    let mut bab = FxHashSet::default();
    let mut depth = 0;
    for current in input.bytes() {
        if current == b'[' {
            cache = [None; 2];
            depth += 1;
        } else if current == b']' {
            cache = [None; 2];
            depth -= 1;
            if depth < 0 {
                panic!("expected well formed bracket groups");
            }
        } else {
            if let (Some(a), Some(b)) = (cache[0], cache[1])
                && current == a
                && current != b
            {
                if depth == 0 {
                    // aba
                    if bab.contains(&[b, a, b]) {
                        return true;
                    }
                    aba.insert([a, b, a]);
                } else {
                    // bab
                    if aba.contains(&[b, a, b]) {
                        return true;
                    }
                    bab.insert([a, b, a]);
                }
            }

            cache = [cache[1], Some(current)];
        }
    }
    false
}

// Part 1: 118 (248.9µs @ 3266 samples)
pub fn part_one(input: &str) -> Option<u64> {
    Some(input.lines().map(supports_tls).filter(|&x| x).count() as _)
}

// Part 2: 260 (350.9µs @ 2753 samples)
pub fn part_two(input: &str) -> Option<u64> {
    Some(input.lines().map(supports_ssl).filter(|&x| x).count() as _)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(2));
    }

    #[rstest]
    #[case(
        "aba[bab]xyz
xyx[xyx]xyx
aaa[kek]eke
zazbz[bzb]cdb",
        3
    )]
    fn test_part_two(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part_two(input), Some(expected));
    }

    #[rstest]
    #[case("abba[mnop]qrst", true)]
    #[case("abcd[bddb]xyyx", false)]
    #[case("aaaa[qwer]tyui", false)]
    #[case("ioxxoj[asdfgh]zxcvbn", true)]
    fn test_supports_tls(#[case] input: &str, #[case] expected: bool) {
        assert_eq!(supports_tls(input), expected);
    }

    #[rstest]
    #[case("aba[bab]xyz", true)]
    #[case("xyx[xyx]xyx", false)]
    #[case("aaa[kek]eke", true)]
    #[case("zazbz[bzb]cdb", true)]
    fn test_supports_ssl(#[case] input: &str, #[case] expected: bool) {
        assert_eq!(supports_ssl(input), expected);
    }
}
