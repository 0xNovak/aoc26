use std::collections::VecDeque;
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
    for i in 1.. {
        if passwd.len() >= (passwd_start + passwd_len) as usize {
            break;
        }
        let new_chars: Vec<char> = passwd.iter().take(i).rev().copied().collect::<Vec<char>>();
        passwd.extend(new_chars);
        passwd.pop_front();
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
