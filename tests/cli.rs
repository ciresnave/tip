use std::{
    io::Write as _,
    process::{Command, Output, Stdio},
};

fn run(input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_tip"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn prints_the_prompts_and_the_tip() {
    let output = run("$1,234.50\n18%\n");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "Welcome to the tip calculator!\n\
         Please enter the total cost before tip: \
         Please enter the tip percentage: \n\
         Tip (18%): 222.21\n"
    );
}

#[test]
fn a_minus_sign_is_ignored_and_the_percentage_is_shown_whole() {
    let output = run("-10\n12.6\n");
    let printed = String::from_utf8(output.stdout).unwrap();
    assert!(printed.ends_with("Tip (13%): 1.26\n"), "{printed}");
}

#[test]
fn a_large_tip_has_no_thousands_separators() {
    let output = run("10000\n20\n");
    let printed = String::from_utf8(output.stdout).unwrap();
    assert!(printed.ends_with("Tip (20%): 2000.00\n"), "{printed}");
}

#[test]
fn an_answer_without_one_number_panics() {
    for input in ["none\n10\n", "1.2.3\n10\n", "10\n\n"] {
        let output = run(input);
        assert!(!output.status.success(), "{input:?}");
        // It does not ask again.
        let printed = String::from_utf8(output.stdout).unwrap();
        assert_eq!(printed.matches("total cost").count(), 1, "{printed}");
    }
}
