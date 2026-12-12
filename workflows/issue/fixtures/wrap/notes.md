This project is a small Rust library, one file: `src/lib.rs`.

- Its tests are in the same file, in the module `tests` at the end. Run them with `cargo test`
  from the project folder; `cargo test NAME` runs the tests whose name contains NAME. There is
  no network: the crate has no dependencies and needs none.
- A new test is a new function with `#[test]` in that module, named for the behaviour it checks
  in lower case with underscores, like its neighbours, and using `assert_eq!` on what `wrap`
  returns.
- An experiment that needs code of its own can be a file `tests/probe_NAME.rs` that uses the
  library as `wrap::wrap` and prints or asserts; `cargo test --test probe_NAME -- --nocapture`
  runs it.
