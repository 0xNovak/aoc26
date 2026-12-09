use std::collections::VecDeque;
//
// REQUIREMENTS: like fucking petabyte of ram
// -- JUST FUCKING KILL ME WHAT IS THE PATTERN
// --- I KNOW THERE IS A WAY WHERE IS IT HOW TO GET TO IT
// --- - in place [x] -- WHAT IS THE PATTERN
// --- AM I SUPOSED TO FUCKING PREDICT HOW MUCH I NEED
// --- IS THAT A PATTERN ???
//
// (after maniatic episode)
// if i knew how much iteration i need i could stop calculating after N'th and could go from there
// -- more readable thougt process --
// if i know whith in which iteration first char of passwd is, i could stop calculating at that.
// in example(seed:abcde; start:60; len:8;), instead of calculating naives approach 11 steaps,
// you could find a way to know that first char of passwd (last in in calculations {reversing}) is c at position 21
// which is calculated at step 6. Which means that you can stop there and take positions
// 13..21.rev() and it is passwd
//
// HOW TO DO IT I DONT FUCKING KNOW DO SOMETHING AND GET TO WORK WHY IM I ONLY ONE THAT DOES
// ANYTHING GET YOUR ASS UP AND THINK
//
// FUCK IT AINT NO BODY GONNA SET YM LIMMITS BUT ME
//
//
pub fn solve(args: &[&str]) {
    let file_path = args.first().expect("No input file provided");
    let input = std::fs::read_to_string(file_path).expect("Failed to read input file");

    let mut passwd_start = 0;
    let mut passwd_len = 0;
    let mut passwd: VecDeque<char> = VecDeque::new();

    for line in input.lines() {
        if let Some(seed) = line.strip_prefix("Seed: ") {
            passwd = seed.chars().collect();
        } else if let Some(start) = line.strip_prefix("Password start: ") {
            passwd_start = start.parse::<u64>().unwrap();
        } else if let Some(len) = line.strip_prefix("Password length: ") {
            passwd_len = len.parse::<u64>().unwrap();
        }
    }
    passwd_start += 100000000000000;
    for i in 1.. {
        if passwd.len() >= (passwd_start + passwd_len) as usize {
            break;
        }
        let new_chars: Vec<char> = passwd.iter().take(i).rev().copied().collect::<Vec<char>>();
        passwd.extend(new_chars);
        passwd.pop_front();
        if i % 10_000 == 0 {
            println!(
                "i({}EE4)::Current length: {} -- {}%",
                i / 10_000,
                passwd.len(),
                passwd.len() as f64 / (passwd_start + passwd_len) as f64 * 100.0
            );
        }
    }
    println!(
        "{}",
        passwd
            .iter()
            .skip(passwd_start as usize)
            .take(passwd_len as usize)
            .collect::<String>()
    );
}
