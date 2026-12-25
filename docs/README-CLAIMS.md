# README claims and tests

Audit of 2026-12-24: each run-time sentence in `README.md` needs a test that fails if it is false.

- Claims audited: 10; 1 had no test.
- Sentences removed or folded away as unpinnable: 0.
- Claims now: 10; tested 10; untested 0.

## Known-bad check of the new tests

One hand break at a time (not cargo-mutants): did the named test fail?

| Test | Failed | Break |
| --- | --- | --- |
| `prints_the_prompts_and_the_tip` | yes | prompt text changed |
| `a_minus_sign_is_ignored_and_the_percentage_is_shown_whole` | yes | percentage not rounded |
| `a_large_tip_has_no_thousands_separators` | yes | thousands separator |
| `an_answer_without_one_number_is_asked_again` | yes | the old `main.rs`, which panics |
| `input_that_ends_early_exits_with_an_error` | yes | the old `main.rs`, which exits 101 |
