use rustc_hash::FxHashSet;

advent_of_code::solution!(1);

#[derive(Debug)]
struct Move {
    turn: Turn,
    dist: i64,
}

#[derive(Debug)]
enum Turn {
    R,
    L,
}

#[derive(Debug)]
enum Dir {
    N,
    E,
    S,
    W,
}

#[derive(Debug)]
struct Pos {
    dir: Dir,
    x: i64,
    y: i64,
}

impl Pos {
    fn turn(&mut self, turn: &Turn) {
        self.dir = match turn {
            Turn::L => match self.dir {
                Dir::N => Dir::W,
                Dir::E => Dir::N,
                Dir::S => Dir::E,
                Dir::W => Dir::S,
            },
            Turn::R => match self.dir {
                Dir::N => Dir::E,
                Dir::E => Dir::S,
                Dir::S => Dir::W,
                Dir::W => Dir::N,
            },
        };
    }

    fn move_by(&mut self, m: &Move) {
        self.turn(&m.turn);
        match self.dir {
            Dir::N => {
                self.y -= m.dist;
            }
            Dir::E => {
                self.x += m.dist;
            }
            Dir::S => {
                self.y += m.dist;
            }
            Dir::W => {
                self.x -= m.dist;
            }
        };
    }

    fn step(&mut self) {
        match self.dir {
            Dir::N => {
                self.y -= 1;
            }
            Dir::E => {
                self.x += 1;
            }
            Dir::S => {
                self.y += 1;
            }
            Dir::W => {
                self.x -= 1;
            }
        };
    }
}

fn parse(input: &str) -> Vec<Move> {
    input
        .trim()
        .split(", ")
        .map(|s| {
            let (dir, d) = s.split_at(1);
            let dist = d.parse::<i64>().expect("a good parse to u64");
            Move {
                turn: match dir {
                    "L" => Turn::L,
                    "R" => Turn::R,
                    _ => panic!("Don't know why there is a {dir}"),
                },
                dist,
            }
        })
        .collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let moves = parse(input);
    let mut pos = Pos {
        dir: Dir::N,
        x: 0,
        y: 0,
    };
    for m in moves {
        pos.move_by(&m);
    }
    Some((pos.x.abs() + pos.y.abs()) as _)
}

pub fn part_two(input: &str) -> Option<u64> {
    let moves = parse(input);
    let mut pos = Pos {
        dir: Dir::N,
        x: 0,
        y: 0,
    };
    let mut visited = FxHashSet::default();
    for m in moves.iter().cycle() {
        pos.turn(&m.turn);
        for _ in 0..m.dist {
            visited.insert((pos.x, pos.y));
            pos.step();
            if visited.contains(&(pos.x, pos.y)) {
                return Some((pos.x.abs() + pos.y.abs()) as _);
            }
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("R2, L3", 5)]
    #[case("R2, R2, R2", 2)]
    #[case("R5, L5, R5, R3", 12)]
    fn test_part_one(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part_one(input), Some(expected));
    }

    #[rstest]
    #[case("R8, R4, R4, R8", 4)]
    fn test_part_two(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part_two(input), Some(expected));
    }
}
