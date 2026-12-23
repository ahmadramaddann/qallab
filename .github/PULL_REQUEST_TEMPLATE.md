## What and why

## Checklist

- [ ] A test failed before this change and passes after it
- [ ] `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --all --check`
- [ ] No network, nothing typed stored, no personal data
- [ ] README, CHANGELOG or docs updated if behaviour changed
- [ ] Manual test on Windows, if `crates/win` changed (say which version)
