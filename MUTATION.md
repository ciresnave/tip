# Mutation record

## At `e4bc3a4`

2026-12-26, cargo-mutants 27.1.0. 11 tests (`cargo test -- --list`). 31 mutants: 29 caught,
1 missed, 1 unviable, 0 timeouts (300 s limit). Baseline passed.

- Missed: `src/main.rs:39` match guard replaced with `true` in `ask`, so a read error is asked again
  for ever. `input_that_cannot_be_read_exits_with_an_error` was added for it and, with that mutant
  applied by hand, failed (on Windows).

## At `7f36b2d`

2026-12-25, cargo-mutants. 6 tests (`cargo test -- --list`). 8 mutants: 8 caught, 0 missed,
0 unviable, 0 timeouts. Baseline passed.

## Earlier run

2026-12-24, commit `63c1c2d0f187e5889ca392df68ce96a68e578a3d`, cargo-mutants.

- 5 tests (`cargo test -- --list`); 5 mutants listed by cargo-mutants.
- Baseline passed. 5 caught, 0 missed, 0 unviable, 0 timeout.
