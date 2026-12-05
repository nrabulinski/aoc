use std::collections::HashSet;

use aoc_lib::{aoc, color_eyre::eyre::Result};

static INPUT: &str = include_str!("../../inputs/day05");

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Button {
    Append(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Del,
}

fn parse_button(btn: &str) -> Button {
    let b = btn.as_bytes();

    if b == b"[oct]" {
        Button::Oct
    } else if b == b"[bksp]" {
        Button::Del
    } else if b.len() == 3 {
        Button::Append((b[1] - b'0') as usize)
    } else if let b'*' | b'/' = b[1] {
        let v = btn[2..btn.len() - 1].parse().unwrap();
        if b[1] == b'*' {
            Button::Mul(v)
        } else {
            Button::Div(v)
        }
    } else {
        let a = (b[1] - b'0') as usize;
        let b = (b[4] - b'0') as usize;
        Button::Replace(a, b)
    }
}

fn digit_to_str(digit: usize) -> &'static str {
    const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
    DIGITS[digit]
}

fn apply_button(display: usize, btn: Button) -> usize {
    match btn {
        Button::Append(a) => display * 10 + a,
        Button::Mul(a) => display * a,
        Button::Div(a) => display / a,
        Button::Replace(from, to) => format!("{display}")
            .replace(digit_to_str(from), digit_to_str(to))
            .parse()
            .unwrap(),
        Button::Oct => format!("{display:o}").parse().unwrap(),
        Button::Del => display / 10,
    }
}

fn part1(input: &str) -> Result<usize> {
    let btns: Vec<_> = input
        .trim()
        .split_ascii_whitespace()
        .map(parse_button)
        .collect();

    let mut numbers = HashSet::new();

    fn recur(
        numbers: &mut HashSet<usize>,
        buttons: &[Button],
        display: usize,
        btns_pressed: usize,
    ) {
        numbers.insert(display);
        if btns_pressed == 3 {
            return;
        }
        for &btn in buttons {
            let new_display = apply_button(display, btn);
            recur(numbers, buttons, new_display, btns_pressed + 1);
        }
    }

    numbers.insert(0);
    recur(&mut numbers, &btns, 0, 0);

    Ok(numbers.into_iter().sum())
}

fn part2(input: &str) -> Result<usize> {
    let btns: Vec<_> = input
        .trim()
        .split_ascii_whitespace()
        .map(parse_button)
        .collect();

    let mut numbers = HashSet::new();

    fn recur(numbers: &mut HashSet<usize>, buttons: &[Button], display: usize) {
        if !numbers.insert(display) {
            return;
        }
        for &btn in buttons {
            let new_display = apply_button(display, btn);
            if new_display > 9999 {
                continue;
            }
            recur(numbers, buttons, new_display);
        }
    }

    recur(&mut numbers, &btns, 0);

    Ok(numbers.into_iter().sum())
}

#[allow(dead_code)]
static EX_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

aoc! {
    INPUT:
    part1 => (EX_INPUT) 4268,
    part2 => (EX_INPUT) 35332647
}
