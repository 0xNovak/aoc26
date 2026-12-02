pub fn solve(args: &[&str]) {
    let file_path = args.first().expect("No input file provided");
    let input = std::fs::read_to_string(file_path).expect("Failed to read input file");
    let mut parser: [u16; 1000] = [0; 1000];

    for line in input.lines() {
        let line_id: u16 = line.parse().unwrap();
        parser[line_id as usize] += 1;
    }

    let mut common3: [(u16, u16); 3] = [(0, 0); 3];
    parser.iter().enumerate().for_each(|(key, amount)| {
        if *amount > common3[0].1 {
            common3[0] = (key as u16, *amount);
            common3.sort_by_key(|(_, v)| *v);
        }
    });
    println!(
        "{}",
        common3.iter().map(|(k, _)| *k as u32).product::<u32>()
    );
}
