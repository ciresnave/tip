# tip

A command-line tip calculator. It asks for the cost before tip and the tip
percentage, then prints the tip.

With [Rust](https://rustup.rs) installed, this installs the `tip` command:

```console
$ cargo install --git https://github.com/ciresnave/tip
```

From a clone of the repository, `cargo run --quiet` runs it without installing:

```console
$ cargo run --quiet
Welcome to the tip calculator!
Please enter the total cost before tip: $1,234.50
Please enter the tip percentage: 18%

Tip (18%): 222.21
```

- Everything except digits and `.` is ignored in what you type, so `$`, `,`, `%`
  and a minus sign make no difference.
- Money is counted in whole cents. The cost takes at most two decimals; the
  percentage takes up to eighteen.
- The tip has two decimals and no thousands separators. The percentage is shown
  rounded to a whole number, but the tip is worked out from the number you typed.
  Both round a half up.
- It takes no arguments, does one calculation and exits. If an answer is not UTF-8 text, has no digits, has two
  points, has too many decimals or is too large, it prints `That is not a number.` and asks that
  question again. If the input ends before both answers, it prints `No more input.` to standard
  error and exits with status 1.

This program is not on crates.io; the `tip` crate there is another project.

## License

MIT
