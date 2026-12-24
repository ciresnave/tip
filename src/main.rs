use std::io::{self, BufRead, Write};

fn main() {
    println!("Welcome to the tip calculator!");
    let mut lines = io::stdin().lock().lines();
    let cost = ask("Please enter the total cost before tip: ", &mut lines);
    let percentage = ask("Please enter the tip percentage: ", &mut lines);
    println!();
    println!(
        "Tip ({:.0}%): {:.2}",
        percentage,
        cost * (percentage / 100f32)
    );
}

/// Asks until an answer holds one number. Exits if the input ends first.
fn ask(prompt: &str, lines: &mut impl Iterator<Item = io::Result<String>>) -> f32 {
    loop {
        print!("{prompt}");
        io::stdout().flush().unwrap();
        let Some(line) = lines.next() else {
            eprintln!("\nNo more input.");
            std::process::exit(1);
        };
        if let Ok(number) = only_float_chars(&line.unwrap()).parse() {
            return number;
        }
        println!("That is not a number.");
    }
}

fn only_float_chars(input: &str) -> String {
    input
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.')
        .collect()
}

#[cfg(test)]
mod tests {
    use super::only_float_chars;

    #[test]
    fn keeps_digits_and_points() {
        assert_eq!(only_float_chars("$1,234.50"), "1234.50");
        assert_eq!(only_float_chars(" 18 %"), "18");
        assert_eq!(only_float_chars("none"), "");
    }
}
