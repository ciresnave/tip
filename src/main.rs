use std::io::{self, BufRead, Write};

fn main() {
    println!("Welcome to the tip calculator!");
    let mut lines = io::stdin().lock().lines();
    let cost = ask(
        "Please enter the total cost before tip: ",
        &mut lines,
        cents,
    );
    let (percentage, places) = ask("Please enter the tip percentage: ", &mut lines, decimal);
    let one = 10u128.pow(places);
    let tip = divide(u128::from(cost) * u128::from(percentage), 100 * one);
    println!();
    println!(
        "Tip ({}%): {}.{:02}",
        divide(u128::from(percentage), one),
        tip / 100,
        tip % 100
    );
}

/// Asks until `parse` accepts an answer. Exits if the input ends first.
fn ask<T>(
    prompt: &str,
    lines: &mut impl Iterator<Item = io::Result<String>>,
    parse: fn(&str) -> Option<T>,
) -> T {
    loop {
        print!("{prompt}");
        io::stdout().flush().unwrap();
        let Some(line) = lines.next() else {
            eprintln!("\nNo more input.");
            std::process::exit(1);
        };
        let answer = match line {
            Ok(line) => parse(&line),
            // The line was not UTF-8; it has been consumed.
            Err(error) if error.kind() == io::ErrorKind::InvalidData => None,
            Err(error) => {
                eprintln!("\nCannot read input: {error}");
                std::process::exit(1);
            }
        };
        if let Some(number) = answer {
            return number;
        }
        println!("That is not a number.");
    }
}

/// The one number among the digits and points of `input`, as its digits and
/// the count of them after the point: "$12.50" is (1250, 2).
fn decimal(input: &str) -> Option<(u64, u32)> {
    let kept: String = input
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let (whole, part) = kept.split_once('.').unwrap_or((&kept, ""));
    let places = u32::try_from(part.len()).ok().filter(|p| *p <= 18)?;
    // A second point, or no digit at all, fails to parse here.
    let digits = format!("{whole}{part}").parse().ok()?;
    Some((digits, places))
}

/// An amount of money in cents. More than two decimals is not an amount.
fn cents(input: &str) -> Option<u64> {
    let (digits, places) = decimal(input)?;
    digits.checked_mul(10u64.pow(2u32.checked_sub(places)?))
}

/// `value / by`, with a half rounded up.
fn divide(value: u128, by: u128) -> u128 {
    let rest = value % by;
    value / by + u128::from(rest >= by - rest)
}

#[cfg(test)]
mod tests {
    use super::{cents, decimal, divide};

    #[test]
    fn reads_the_digits_and_the_point() {
        assert_eq!(decimal("$1,234.50"), Some((123_450, 2)));
        assert_eq!(decimal(" 18 %"), Some((18, 0)));
        assert_eq!(decimal(".5"), Some((5, 1)));
        assert_eq!(decimal("5."), Some((5, 0)));
        assert_eq!(decimal("0.000000000000000001"), Some((1, 18)));
        for bad in ["none", "", ".", "1.2.3", "0.0000000000000000001"] {
            assert_eq!(decimal(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn counts_money_in_cents() {
        assert_eq!(cents("12"), Some(1200));
        assert_eq!(cents("12.5"), Some(1250));
        assert_eq!(cents("12.05"), Some(1205));
        assert_eq!(cents("12.005"), None);
        assert_eq!(cents("999999999999999999"), None);
    }

    #[test]
    fn rounds_a_half_up() {
        assert_eq!(divide(249, 100), 2);
        assert_eq!(divide(250, 100), 3);
    }
}
