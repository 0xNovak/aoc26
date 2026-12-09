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
    let mut passwd_presim: VecDeque<char> = VecDeque::new();

    for line in input.lines() {
        if let Some(seed) = line.strip_prefix("Seed: ") {
            passwd_presim = seed.chars().collect();
        } else if let Some(start) = line.strip_prefix("Password start: ") {
            passwd_start = start.parse::<u64>().unwrap();
        } else if let Some(len) = line.strip_prefix("Password length: ") {
            passwd_len = len.parse::<u64>().unwrap();
        }
    }
    passwd_start += 100000000000000;

    let mut ext_it: (usize, usize) = (0, 0);

    // find in which iteration passwords shits are set to their target positions
    // (pass_start..pass_start+len)
    let mut left_most_offset = 0;
    {
        let mut tmp_last_index = passwd_presim.len();
        for i in 1.. {
            tmp_last_index += i; // use temporarly naive_iter and reasign it to i at end
            if tmp_last_index >= passwd_start as usize && ext_it.0 == 0 {
                left_most_offset = passwd_start as usize - tmp_last_index + i;
                ext_it.0 = i; // left most
            }
            if tmp_last_index >= (passwd_start + passwd_len) as usize {
                ext_it.1 = i; // right most
                break;
            }
        }
    }
    let mut needed_iterations = 1;
    // find in which step extremes are calculated
    {
        let mut tmp_last_index = passwd_presim.len();
        for i in 1.. {
            tmp_last_index += i; // use temporarly naive_iter and reasign it to i at end
            if tmp_last_index >= ext_it.1 * 2 {
                needed_iterations = i; // right most will be calculated --- i think?
                break;
            }
        }
    }

    for i in 1..=needed_iterations {
        if passwd_presim.len() >= (passwd_start + passwd_len) as usize {
            break;
        }
        let new_chars: Vec<char> = passwd_presim
            .iter()
            .take(i)
            .rev()
            .copied()
            .collect::<Vec<char>>();
        passwd_presim.extend(new_chars);
        passwd_presim.pop_front();
    }
    // 0'th char -> needed_iterations'th char of original

    //simulate pass_extr_iter.0 and then .1 if they're not same and find offstet
    let mut passwd_junk: Vec<char> = vec![];
    passwd_junk = passwd_presim
        .iter()
        .skip(ext_it.0 - needed_iterations)
        .take(ext_it.0)
        .rev()
        .copied()
        .collect();
    if ext_it.0 != ext_it.1 {
        let chars: Vec<char> = passwd_presim
            .iter()
            .skip(ext_it.1 - needed_iterations)
            .take(ext_it.1)
            .rev()
            .copied()
            .collect();
        passwd_junk.extend(chars);
    }

    println!(
        "{}",
        passwd_junk
            .iter()
            .skip(left_most_offset)
            .take(passwd_len as usize)
            .collect::<String>()
    );
}
