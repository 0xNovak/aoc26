use crate::common::*;
use std::collections::{HashSet, hash_set};
fn apply_all_buttons(
    buttons: &[Button],
    initial_value: i32,
    seen_values: &HashSet<i32>,
) -> hash_set::HashSet<i32> {
    let mut possible_values = hash_set::HashSet::new();
    for button in buttons {
        let new_value = apply_button(button, initial_value);
        if new_value < 10000 {
            possible_values.insert(new_value);
            if !seen_values.contains(&new_value) {
                println!(
                    "Applying button {:?} to value {} gives new value {}",
                    button, initial_value, new_value
                );
                let seen_values = possible_values
                    .clone()
                    .union(seen_values)
                    .cloned()
                    .collect();
                possible_values.extend(apply_all_buttons(buttons, new_value, &seen_values));
            }
        }
    }
    possible_values
}

pub fn solve(args: &[&str]) {
    let file_path = args.first().expect("No input file provided");
    let input = std::fs::read_to_string(file_path).expect("Failed to read input file");
    let keys: Vec<Button> = map_input_into_buttons(&input);
    let posible_values = apply_all_buttons(&keys, 0, &HashSet::new());
    println!("{:#?}", posible_values.iter());
    println!("{}", posible_values.iter().sum::<i32>());
}
