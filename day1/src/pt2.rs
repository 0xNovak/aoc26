use std::collections::HashMap;

pub fn solve(args: &[&str]) {
    let file_path = args.first().expect("No input file provided");
    let input = std::fs::read_to_string(file_path).expect("Failed to read input file");
    let mut parser: HashMap<u16, u16> = HashMap::new();

    for line in input.lines() {
        let line_id: u16 = line.parse().unwrap();
        *parser.entry(line_id).or_insert(0) += 1;
    }
    let mut common3: [(u16, u16); 3] = [(0, 0xff); 3];
    parser.iter().for_each(|(key, amount)| {
        if *amount < common3[2].1 {
            common3[2] = (*key, *amount);
            common3.sort_by_key(|(_, v)| *v);
        }
    });
    println!(
        "{}",
        common3.iter().map(|(k, _)| *k as u32).product::<u32>()
    );
}
