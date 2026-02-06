use nom::{
    IResult, Parser,
    bytes::complete::take_while1,
    character::complete::{self, alpha1, char, line_ending},
    combinator::map,
    multi::separated_list1,
    sequence::delimited,
};
use rustc_hash::FxHashMap;

advent_of_code::solution!(4);

#[derive(Debug)]
struct Room<'a> {
    name: &'a str,
    sector: u64,
    hash: &'a str,
}

impl Room<'_> {
    #[allow(dead_code)]
    fn frequencies(&self) -> FxHashMap<u8, u16> {
        let mut counter = FxHashMap::default();
        for b in self.name.bytes().filter(|&b| b != b'-') {
            *counter.entry(b).or_default() += 1;
        }
        counter
    }

    #[allow(dead_code)]
    fn get_hash(&self) -> String {
        let mut freqs: Vec<(char, u16)> = self
            .frequencies()
            .into_iter()
            .map(|(c, f)| (c as char, f))
            .collect();
        freqs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        freqs.iter().map(|(b, _)| b).take(5).collect()
    }

    fn is_real(&self) -> bool {
        let mut counts = [0u16; 26];
        for b in self.name.bytes() {
            if b != b'-' {
                counts[(b - b'a') as usize] += 1;
            }
        }
        let mut letters = [0; 26];
        for (i, it) in letters.iter_mut().enumerate() {
            *it = i as u8;
        }
        letters
            .sort_unstable_by(|&a, &b| counts[b as usize].cmp(&counts[a as usize]).then(a.cmp(&b)));
        self.hash
            .bytes()
            .zip(letters.iter())
            .take(5)
            .all(|(h, &i)| h == b'a' + i)
    }

    fn decrypt(&self) -> String {
        let base = b'a' as u64;
        self.name
            .bytes()
            .map(|b| {
                (if b == b'-' {
                    b' '
                } else {
                    (base + (self.sector + (b as u64) - base) % 26) as u8
                }) as char
            })
            .collect::<String>()
    }
}

fn parser(input: &str) -> IResult<&str, Vec<Room<'_>>> {
    separated_list1(line_ending, room).parse(input)
}

fn room(input: &str) -> IResult<&str, Room<'_>> {
    map((name, complete::u64, hash), |(name, sector, hash)| Room {
        name,
        sector,
        hash,
    })
    .parse(input)
}

fn name(input: &str) -> IResult<&str, &str> {
    take_while1(|c: char| c.is_ascii_lowercase() || c == '-').parse(input)
}

fn hash(input: &str) -> IResult<&str, &str> {
    delimited(char('['), alpha1, char(']')).parse(input)
}

// Part 1: 137896 (160.1µs @ 4817 samples)
pub fn part_one(input: &str) -> Option<u64> {
    let (_, rooms) = parser.parse(input).expect("a good parse");
    Some(
        rooms
            .iter()
            .filter_map(|room| {
                if room.is_real() {
                    Some(room.sector)
                } else {
                    None
                }
            })
            .sum::<u64>(),
    )
}

// Part 2: 501 (67.4µs @ 10000 samples)
pub fn part_two(input: &str) -> Option<u64> {
    let (_, rooms) = parser.parse(input).expect("a good parse");
    let target = "northpole object storage ";
    rooms
        .iter()
        .find(|room| room.decrypt() == target)
        .map(|room| room.sector)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(
        "aaaaa-bbb-z-y-x-123[abxyz]
a-b-c-d-e-f-g-h-987[abcde]
not-a-real-room-404[oarel]
totally-real-room-200[decoy]",
        1514
    )]
    fn test_part_one(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part_one(input), Some(expected));
    }

    #[rstest]
    #[case("qzmt-zixmtkozy-ivhz-343[abcd]", 1514)]
    fn test_part_two(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part_two(input), Some(expected));
    }
}
