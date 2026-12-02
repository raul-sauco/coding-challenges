advent_of_code::solution!(2);

#[derive(Debug, PartialEq, PartialOrd, Eq, Ord, Clone, Copy)]
enum Waypoint {
    RED,
    ORANGE,
    YELLOW,
    GREEN,
    BLUE,
    VIOLET,
}

impl TryFrom<char> for Waypoint {
    type Error = String;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Self::RED),
            'o' => Ok(Self::ORANGE),
            'y' => Ok(Self::YELLOW),
            'g' => Ok(Self::GREEN),
            'b' => Ok(Self::BLUE),
            'v' => Ok(Self::VIOLET),
            _ => Err(format!("Invalid value '{c}'")),
        }
    }
}

impl Waypoint {
    fn dist(&self, b: &Waypoint) -> u64 {
        let (a, mut b) = (*self as u64, *b as u64);
        if b <= a {
            b += 6;
        }
        b - a
    }
}

fn get_travel_distance(waypoints: &[Waypoint]) -> u64 {
    let mut dist;
    let mut total_travel = 0;
    for i in 0..waypoints.len() {
        let a = if i == 0 {
            &Waypoint::RED
        } else {
            &waypoints[i - 1]
        };
        dist = a.dist(&waypoints[i]);
        // println!("{:?}:{:?} -> {}", a, waypoints[i], dist);
        total_travel += dist;
    }
    total_travel
}

pub fn part_one(input: &str) -> Option<u64> {
    let waypoints: Vec<Waypoint> = input
        .trim_end()
        .chars()
        .map(Waypoint::try_from)
        .collect::<Result<_, _>>()
        .unwrap();
    Some(get_travel_distance(&waypoints))
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut waypoints: Vec<Waypoint> = input
        .trim_end()
        .chars()
        .map(Waypoint::try_from)
        .collect::<Result<_, _>>()
        .unwrap();

    // Arrange all reds first
    waypoints.sort_unstable_by(|a, b| a.cmp(b));

    let idx_last_red = waypoints.iter().rposition(|w| w == &Waypoint::RED).unwrap();

    let sum_reds = ((idx_last_red + 1) * 6) as u64;
    let mut remaining = waypoints[idx_last_red + 1..].to_vec();
    remaining.reverse();
    let others = get_travel_distance(&remaining);

    Some(sum_reds + others)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_part_one(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part_one(input), Some(expected));
    }

    #[rstest]
    #[case("rybryb", 32)]
    #[case("rvvvbg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_part_two(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part_two(input), Some(expected));
    }
}
