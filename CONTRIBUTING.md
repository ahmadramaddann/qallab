# Contributing

Thank you. Qallap sees every key typed on the computer it runs on, so it is kept
small and readable, and a few rules are firm.

## Firm rules

1. **No network.** No networking crate, no Windows networking feature, no update check.
2. **Typed text is never stored.** Nothing typed, selected or converted goes to disk or logs.
3. **Nothing changes unasked.** When in doubt, do nothing.
4. **Exact erasing.** A fix removes exactly the characters that were typed.
5. **No personal data** in code, tests, suggestions or issues.

## Working on it

```sh
cargo test                                   # works on Linux and Windows
cargo clippy --all-targets -- -D warnings
cargo fmt --all
rustup target add x86_64-pc-windows-gnu      # once, on Linux
cargo clippy --target x86_64-pc-windows-gnu --all-targets -- -D warnings
```

Put every decision in `crates/core`, which has no dependencies and can be tested
anywhere. `crates/win` and `linux/extension` only connect those decisions to Windows
and GNOME. Write the failing
test first. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and
[docs/testing.md](docs/testing.md).

Anything people see (icons, pages, release pictures) follows the brand in
[docs/brand](docs/brand/README.md).

Commit messages: `type(scope): summary`, for example `fix(core): count lam-alef`.
