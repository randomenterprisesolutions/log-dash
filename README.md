# log-dash
 Simple standalone log viewer for json newline delimited log files. It tries to read files with the following extensions and ignores files, that do not contain new-line delimited json:
 - .json
 - .jsonl
 - .txt
 - .text
 - .log

# Build

## Binary

```sh
cargo build --release
```

## App Bundle

Requires [`cargo-bundle`](https://github.com/burntSushi/cargo-bundle):

```sh
cargo install cargo-bundle
```

**macOS** – produces `target/release/bundle/osx/Log Dashboard.app`:

```sh
cargo bundle --release
```

**Windows** – produces `target/release/bundle/windows/`:

```sh
cargo bundle --release
```
