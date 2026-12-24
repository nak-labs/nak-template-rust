# nak app template (Rust)

A starting point for a `.nak` app written in Rust for [nak](https://github.com/nak-labs/nak). Click **Use this template** on GitHub, or clone this repository.

## Setup

Install the [nak](https://github.com/nak-labs/nak) client, install `nak-pack` once, and generate a signing key:

```sh
cargo install nak-pack
nak-pack keygen my.key
```

The key is your identity as a publisher. Keep it safe and out of git.

## Build and run

```sh
nak-pack build --key my.key
nak my-app.nak
```

`nak-pack build` combines two steps into one: running `cargo build --release` for `riscv32im-unknown-none-elf` and signing the resulting ELF into `my-app.nak` beside `Cargo.toml` (equivalent to running `cargo build --release` followed by `nak-pack pack target/riscv32im-unknown-none-elf/release/my-app --key my.key --out my-app.nak`). `rust-toolchain.toml` installs the target on the first build. The build also writes `my-app.sym`, which gives the banner of a crash its function, file, and line.

## Next steps

- Rename the package in `Cargo.toml` and the title in `src/main.rs`.
- Add `"-C", "llvm-args=-inline-threshold=2000"` to `.cargo/config.toml` when a hot loop needs more inlining.

## License

This template is licensed under [MIT-0](LICENSE) (MIT No Attribution).
