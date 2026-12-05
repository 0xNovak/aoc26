use crate::common::*;
use std::collections::hash_set;
fn find_functional_as_first(buttons: &[Button]) -> Vec<Button> {
    let mut output = Vec::new();
    for button in buttons {
        match button {
            Button::Append(_) => output.push(*button),
            Button::Replace((0, _)) => output.push(*button),
            _ => {}
        }
    }
    output
}
fn find_all_posible_values_with_3_buttons(buttons: [&[Button]; 3]) -> hash_set::HashSet<i32> {
    let mut possible_values = hash_set::HashSet::new();
    for initial_button in buttons[0] {
        for second_button in buttons[1] {
            for third_button in buttons[2] {
                let mut value = 0;
                value = apply_button(initial_button, value);
                value = apply_button(second_button, value);
                value = apply_button(third_button, value);
                possible_values.insert(value);
            }
        }
    }
    possible_values
}
pub fn solve(args: &[&str]) {
    let file_path = args.first().expect("No input file provided");
    let input = std::fs::read_to_string(file_path).expect("Failed to read input file");
    let keys: Vec<Button> = map_input_into_buttons(&input);
    let inpactfull_initial_buttons = find_functional_as_first(&keys);
    let posible_values = find_all_posible_values_with_3_buttons([
        inpactfull_initial_buttons.as_slice(),
        &keys,
        &keys,
    ]);
    println!("{}", posible_values.iter().sum::<i32>());
}
