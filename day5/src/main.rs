use std::ops::Index;
mod common;

mod pt1;
mod pt2;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("1") => pt1::solve(
            args.iter()
                .map(|s| s.as_str())
                .collect::<Vec<&str>>()
                .index(2..),
        ),
        Some("2") => pt2::solve(
            args.iter()
                .map(|s| s.as_str())
                .collect::<Vec<&str>>()
                .index(2..),
        ),
        _ => println!("Please specify 'pt1' or 'pt2' as the first argument."),
    }
}
