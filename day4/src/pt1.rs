use std::collections::HashSet;
fn is_len_enough(line: &str, len: usize) -> bool {
    if len <= 1 {
        return true;
    }
    let mut line_colected = line.chars().collect::<Vec<char>>();
    for i in len..line_colected.len() {
        let other_c = line_colected[i % len];
        let curr_c = line_colected[i];
        if other_c != curr_c && other_c != '?' && curr_c != '?' {
            return false;
        }
        if other_c == '?' {
            line_colected[i % len] = curr_c;
        }
    }
    true
}
fn find_minimal_pattern_len(line: &str) -> usize {
    let mut required_indexes: HashSet<char> = HashSet::new();
    for c in line.chars() {
        if c != '?' {
            required_indexes.insert(c);
        }
    }
    if required_indexes.is_empty() {
        return 1;
    }
    for i in required_indexes.len()..=line.len() {
        if is_len_enough(line, i) {
            return i;
        }
    }
    panic!("No valid pattern length found for line: {}", line);
}
pub fn solve(args: &[&str]) {
    let file_path = args.first().expect("No input file provided");
    let input = std::fs::read_to_string(file_path).expect("Failed to read input file");
    let mut total_instructions = 0;
    for line in input.lines() {
        let len = find_minimal_pattern_len(line);
        total_instructions += len;
    }
    println!("\nTotal instructions: {}", total_instructions);
}
