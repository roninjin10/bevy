The engine port uses Blood for all implementations. Write a failing test first, implement the behavior and refactor under the same tests. Compare against the pinned Bevy sources using `./verify/parity.sh`. Keep Rust confined to upstream code and reference fixtures.

Run commands from this directory. The Blood toolchain is pinned in `workspace.blood`. Run `blood guide` for syntax and `blood guide std` for standard library signatures. Run `blood test` while iterating, then `blood check`, `blood lint` and `blood test --release`.
