pub fn solve(args: &[&str]) {
    let file_path = args.first().expect("No input file provided");
    let _input = std::fs::read_to_string(file_path).expect("Failed to read input file");
}
