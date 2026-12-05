#[derive(Debug, Copy, Clone)]
pub enum Button {
    Append(i32),
    Multiply(i32),
    IntDvide(i32),
    Replace((i32, i32)),
    Octal,
    Backspace,
}
pub fn map_input_into_buttons(input: &str) -> Vec<Button> {
    input
        .split(' ')
        .map(|s| {
            let s = s.trim().replace(['[', ']'], "");
            match s.chars().next().unwrap() {
                '*' => Button::Multiply(s[1..].parse().unwrap()),
                '/' => Button::IntDvide(s[1..].parse().unwrap()),
                'o' => Button::Octal,
                'b' => Button::Backspace,
                _ => {
                    if let Some(arrow) = s.find("->") {
                        let a = s[..arrow].parse().unwrap();
                        let b = s[arrow + 2..].parse().unwrap();
                        Button::Replace((a, b))
                    } else {
                        Button::Append(s.parse().unwrap())
                    }
                }
            }
        })
        .collect()
}
pub fn apply_button(button: &Button, value: i32) -> i32 {
    match button {
        Button::Append(digit) => value * 10 + digit,
        Button::Multiply(factor) => value * factor,
        Button::IntDvide(divisor) => value / divisor,
        Button::Replace((old_digit, new_digit)) => value
            .to_string()
            .replace(&old_digit.to_string(), &new_digit.to_string())
            .parse::<i32>()
            .unwrap(),
        Button::Octal => format!("{:o}", value).parse::<i32>().unwrap(),
        Button::Backspace => value / 10,
    }
}
