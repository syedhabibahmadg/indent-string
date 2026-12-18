# indent-string-port

Rust port of [indent-string 6.0.0](https://github.com/sindresorhus/indent-string/tree/4d37be9198352c1ff458e377d60a88797f0cd666).
The dependency-free library preserves CRLF, Unicode line separators,
JavaScript whitespace rules, and dollar replacements within custom indents.

```rust
use indent_string_port::indent_string;

assert_eq!(indent_string("one\ntwo", 2, " ", false), "  one\n  two");
```

The Rust API uses a nonnegative integer count and explicit options.
Run `cargo test --locked --offline`. See [LICENSE](LICENSE) for attribution.
