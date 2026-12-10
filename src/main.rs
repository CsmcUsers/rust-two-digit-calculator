use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

/// Returns true when `value` is a two-digit integer.
///
/// Both positive values (10..=99) and negative values (-99..=-10) count as
/// two-digit numbers.
fn is_two_digit(value: i32) -> bool {
    (10..=99).contains(&value) || (-99..=-10).contains(&value)
}

/// Adds two two-digit integers.
fn add_two_digit_numbers(first: i32, second: i32) -> Result<i32, String> {
    if !is_two_digit(first) {
        return Err(format!("第一個數字必須是二位數（10 到 99，或 -99 到 -10），收到：{first}"));
    }
    if !is_two_digit(second) {
        return Err(format!("第二個數字必須是二位數（10 到 99，或 -99 到 -10），收到：{second}"));
    }

    Ok(first + second)
}

fn parse_number(text: &str, label: &str) -> Result<i32, String> {
    text.trim()
        .parse::<i32>()
        .map_err(|_| format!("{label}不是有效的整數：{}", text.trim()))
}

fn prompt_number(label: &str) -> Result<i32, String> {
    print!("請輸入{label}二位數：");
    io::stdout()
        .flush()
        .map_err(|error| format!("無法顯示輸入提示：{error}"))?;

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .map_err(|error| format!("無法讀取輸入：{error}"))?;

    parse_number(&input, label)
}

fn run() -> Result<(), String> {
    let arguments: Vec<String> = env::args().skip(1).collect();

    let (first, second) = match arguments.as_slice() {
        [] => (prompt_number("第一個")?, prompt_number("第二個")?),
        [first, second] => (
            parse_number(first, "第一個數字")?,
            parse_number(second, "第二個數字")?,
        ),
        _ => {
            return Err(
                "用法：cargo run -- <第一個二位數> <第二個二位數>\n例如：cargo run -- 12 34"
                    .to_string(),
            )
        }
    };

    let sum = add_two_digit_numbers(first, second)?;
    println!("{first} + {second} = {sum}");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("錯誤：{message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_positive_two_digit_numbers() {
        assert_eq!(add_two_digit_numbers(12, 34), Ok(46));
        assert_eq!(add_two_digit_numbers(99, 99), Ok(198));
    }

    #[test]
    fn adds_negative_two_digit_numbers() {
        assert_eq!(add_two_digit_numbers(-12, 34), Ok(22));
        assert_eq!(add_two_digit_numbers(-99, -10), Ok(-109));
    }

    #[test]
    fn rejects_numbers_that_are_not_two_digits() {
        assert!(add_two_digit_numbers(9, 34).is_err());
        assert!(add_two_digit_numbers(12, 100).is_err());
        assert!(add_two_digit_numbers(0, 10).is_err());
    }
}
