# Contributing

## Setup

Install Rust with [rustup](https://rustup.rs). Then:

```sh
cargo test
```

## Pull requests

- Open them against the **default branch** of this repository.
- Put `Closes #N` in the description, where `N` is the issue you are working on.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`
  must pass.

## Rules that must hold

- The contract never holds funds.
- Only the payer can authorise a payment.
- Changing the arguments of `pay` breaks the backend's receipt reading, so change
  both together.
