use rustc_hash::FxHashMap;

advent_of_code::solution!(2);

#[derive(Debug)]
enum Step {
    U,
    R,
    D,
    L,
}

#[derive(Debug, Hash, Eq, PartialEq)]
struct Pos {
    x: i8,
    y: i8,
}

impl Pos {
    fn get_num(&self) -> char {
        match self.x {
            -1 => match self.y {
                -1 => '1',
                0 => '4',
                1 => '7',
                _ => panic!("y should not be {}", self.y),
            },
            0 => match self.y {
                -1 => '2',
                0 => '5',
                1 => '8',
                _ => panic!("y should not be {}", self.y),
            },

            1 => match self.y {
                -1 => '3',
                0 => '6',
                1 => '9',
                _ => panic!("y should not be {}", self.y),
            },

            _ => panic!("x should not be {}", self.x),
        }
    }
}

#[derive(Debug)]
struct Pad {
    pos: Pos,
    buttons: FxHashMap<Pos, char>,
}

impl Pad {
    //     0 1 2 3 4  x
    // 0       1
    // 1     2 3 4
    // 2   5 6 7 8 9
    // 3     A B C
    // 4       D
    // y
    fn new() -> Pad {
        let mut buttons = FxHashMap::default();
        let mut pos = Pos { x: 0, y: 0 };
        let init = [
            (2, 0, '1'),
            (1, 1, '2'),
            (2, 1, '3'),
            (3, 1, '4'),
            (0, 2, '5'),
            (1, 2, '6'),
            (2, 2, '7'),
            (3, 2, '8'),
            (4, 2, '9'),
            (1, 3, 'A'),
            (2, 3, 'B'),
            (3, 3, 'C'),
            (2, 4, 'D'),
        ];
        for (x, y, c) in init {
            if c == '5' {
                pos = Pos { x, y };
            }
            buttons.insert(Pos { x, y }, c);
        }
        Pad { pos, buttons }
    }

    fn next(&mut self, step: &Step) -> Pos {
        match step {
            Step::U => Pos {
                y: self.pos.y - 1,
                ..self.pos
            },
            Step::R => Pos {
                x: self.pos.x + 1,
                ..self.pos
            },
            Step::D => Pos {
                y: self.pos.y + 1,
                ..self.pos
            },
            Step::L => Pos {
                x: self.pos.x - 1,
                ..self.pos
            },
        }
    }

    fn process(&mut self, moves: Vec<Vec<Step>>) -> String {
        let mut res = String::with_capacity(moves.len());
        let mut next;
        for mv in moves {
            for step in mv {
                next = self.next(&step);
                if self.buttons.contains_key(&next) {
                    self.pos = next;
                }
            }
            if let Some(button) = self.buttons.get(&self.pos) {
                res.push(*button);
            } else {
                panic!("Expected {:?} to be a valid button position", &self.pos);
            }
        }
        res
    }
}

fn parse(input: &str) -> Vec<Vec<Step>> {
    input
        .lines()
        .map(|line| {
            line.bytes()
                .map(|c| match c {
                    b'U' => Step::U,
                    b'R' => Step::R,
                    b'D' => Step::D,
                    b'L' => Step::L,
                    _ => panic!("did not expect {c}"),
                })
                .collect()
        })
        .collect()
}

// Part 1: 98575 (20.1µs @ 10000 samples)
pub fn part_one(input: &str) -> Option<String> {
    let moves = parse(input);
    let mut pos = Pos { x: 0, y: 0 };
    let mut res = String::with_capacity(moves.len());
    for mv in moves {
        for step in mv {
            match step {
                Step::U => pos.y = (-1).max(pos.y - 1),
                Step::R => pos.x = 1.min(pos.x + 1),
                Step::D => pos.y = 1.min(pos.y + 1),
                Step::L => pos.x = (-1).max(pos.x - 1),
            }
        }
        res.push(pos.get_num());
    }
    Some(res)
}

// Part 2: CD8D4 (24.3µs @ 10000 samples)
pub fn part_two(input: &str) -> Option<String> {
    let moves = parse(input);
    let mut pad = Pad::new();
    Some(pad.process(moves))
}

#[allow(dead_code)]
fn get_pad() -> FxHashMap<Pos, char> {
    let mut dial = FxHashMap::default();
    let buttons = [
        (2, 0, '1'),
        (1, 1, '2'),
        (2, 1, '3'),
        (3, 1, '4'),
        (0, 2, '5'),
        (1, 2, '6'),
        (2, 2, '7'),
        (3, 2, '8'),
        (4, 2, '9'),
        (1, 3, 'A'),
        (2, 3, 'B'),
        (3, 3, 'C'),
        (2, 4, 'C'),
    ];
    for (x, y, c) in buttons {
        dial.insert(Pos { x, y }, c);
    }
    dial
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(
        r"ULL
RRDDD
LURDL
UUUUD",
        "1985"
    )]
    fn test_part_one(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(part_one(input), Some(expected.to_owned()));
    }

    #[rstest]
    #[case(
        r"ULL
RRDDD
LURDL
UUUUD",
        "5DB3"
    )]
    fn test_part_two(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(part_two(input), Some(expected.to_owned()));
    }
}
