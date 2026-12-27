use std::{
    io::Write as _,
    process::{Command, Output, Stdio},
};

fn run(input: impl AsRef<[u8]>) -> Output {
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
        .write_all(input.as_ref())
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
fn an_answer_without_one_number_is_asked_again() {
    for bad in ["none", "1.2.3", ""] {
        let output = run(format!("{bad}\n10\n{bad}\n20\n"));
        assert!(output.status.success(), "{bad:?}");
        let printed = String::from_utf8(output.stdout).unwrap();
        assert_eq!(printed.matches("total cost").count(), 2, "{printed}");
        assert_eq!(printed.matches("tip percentage").count(), 2, "{printed}");
        assert_eq!(printed.matches("That is not a number.\n").count(), 2);
        assert!(printed.ends_with("Tip (20%): 2.00\n"), "{printed}");
    }
}

#[test]
fn an_answer_that_is_not_utf8_is_asked_again() {
    let output = run(b"\xff\n10\n20\n");
    assert!(output.status.success());
    let printed = String::from_utf8(output.stdout).unwrap();
    assert_eq!(printed.matches("total cost").count(), 2, "{printed}");
    assert!(printed.ends_with("Tip (20%): 2.00\n"), "{printed}");
}

#[test]
fn input_that_ends_early_exits_with_an_error() {
    for input in ["", "10\n", "none\n"] {
        let output = run(input);
        assert_eq!(output.status.code(), Some(1), "{input:?}");
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains("No more input."), "{error}");
    }
}

#[test]
fn money_is_exact_and_a_half_cent_is_rounded_up() {
    for (input, tip) in [
        ("0.10\n25\n", "Tip (25%): 0.03\n"),
        ("1234567.89\n100\n", "Tip (100%): 1234567.89\n"),
        ("10\n12.5\n", "Tip (13%): 1.25\n"),
    ] {
        let printed = String::from_utf8(run(input).stdout).unwrap();
        assert!(printed.ends_with(tip), "{printed}");
    }
}

#[test]
fn a_cost_with_three_decimals_is_asked_again() {
    let output = run("1.005\n10\n20\n");
    let printed = String::from_utf8(output.stdout).unwrap();
    assert_eq!(printed.matches("total cost").count(), 2, "{printed}");
    assert!(printed.ends_with("Tip (20%): 2.00\n"), "{printed}");
}

#[test]
fn input_that_cannot_be_read_exits_with_an_error() {
    // A directory on Unix and a write-only file on Windows: reading either fails.
    #[cfg(unix)]
    let input = std::fs::File::open(".").unwrap();
    #[cfg(windows)]
    let input =
        std::fs::File::create(std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("write-only"))
            .unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_tip"))
        .stdin(input)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let started = std::time::Instant::now();
    while child.try_wait().unwrap().is_none() {
        if started.elapsed().as_secs() >= 10 {
            child.kill().unwrap();
            panic!("still asking after a read error");
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("Cannot read input"), "{error}");
}

#[test]
fn arguments_are_ignored() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_tip"))
        .args(["--help", "100", "50"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"10\n20\n").unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let printed = String::from_utf8(output.stdout).unwrap();
    assert!(printed.ends_with("Tip (20%): 2.00\n"), "{printed}");
}
