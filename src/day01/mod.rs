use std::{fs::read_to_string, str::FromStr};

use anyhow::anyhow;
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    static ref RE_TURN: Regex = Regex::new(r"^(L|R)(\d+)").unwrap();
}

#[derive(Debug, PartialEq, PartialOrd)]
enum Direction {
    L,
    R,
}
impl FromStr for Direction {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "L" => Ok(Self::L),
            "R" => Ok(Self::R),
            _ => Err(anyhow!("Invalid value: {:?}", s)),
        }
    }
}

#[derive(Debug, PartialEq, PartialOrd)]
struct Turn(Direction, usize);
impl FromStr for Turn {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let captures = RE_TURN.captures(s);

        match captures {
            Some(cap) => Ok(Self(
                Direction::from_str(cap.get(1).unwrap().as_str())?,
                cap.get(2).unwrap().as_str().parse()?,
            )),
            None => Err(anyhow!("Failed to convert {:?} to Direction", s)),
        }
    }
}
impl Turn {
    fn value(&self) -> isize {
        match self.0 {
            Direction::L => self.1.cast_signed() * -1,
            Direction::R => self.1.cast_signed(),
        }
    }
}

fn normalize(x: isize, n: usize) -> (isize, usize) {
    if x > 99 {
        normalize(x - 100, n + 1)
    } else if x < 0 {
        normalize(100 + x, n + 1)
    } else {
        (x, n)
    }
}

fn get_password(turns: &[Turn]) -> usize {
    turns
        .iter()
        .fold((50, 0), |acc, turn| normalize(acc.0 + turn.value(), acc.1))
        .1
}

pub fn run() -> Result<(), anyhow::Error> {
    let input = read_to_string("./inputs/day01.txt")?;

    let turns: Vec<Turn> = input
        .split_terminator("\n")
        .filter_map(|s| Turn::from_str(s).ok())
        .collect();

    println!("Password: {}", get_password(&turns));

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_turn_from_str() {
        let res = Turn::from_str("L35").unwrap();

        assert_eq!(res, Turn(Direction::L, 35))
    }

    #[test]
    fn test_turn_value() {
        let mut res = Turn::from_str("L30").unwrap().value();

        assert_eq!(res, -30);

        res = Turn::from_str("R1400").unwrap().value();

        assert_eq!(res, 1400)
    }

    #[test]
    fn test_get_password_large_n() {
        let mut res = get_password(&[Turn::from_str("R1000").unwrap()]);

        assert_eq!(res, 10);

        res = get_password(&[Turn::from_str("L1000").unwrap()]);

        assert_eq!(res, 10);
    }

    #[test]
    fn test_get_password() {
        let turns: Vec<Turn> = [
            "L68", "L30", "R48", "L5", "R60", "L55", "L1", "L99", "R14", "L82",
        ]
        .iter()
        .map(|&s| Turn::from_str(s).unwrap())
        .collect();

        let res = get_password(&turns);

        assert_eq!(res, 6)
    }
}
