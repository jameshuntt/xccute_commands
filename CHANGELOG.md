# Changelog

## 0.1.2 (2026-12-01)

every builder here renders one shell string, and `cargo` was one of them (`CargoBuilder`). a program that runs cargo checks on paths it did not write (a manifest path with a space, a package name from a descriptor) had to quote them into that string and run it under `sh -c`. `cargo_argv` gives the six cargo lines a package check runs as argv: the program is `cargo`, each value is its own argument, and nothing goes through a shell.

### what's new

- `xccute_commands::cargo_argv`, reached by its module path only; nothing new at the crate root, and `CargoBuilder` is unchanged: [src/lib.rs L14](https://github.com/jameshuntt/xccute_commands/blob/dd86a32788bec3928c8c4229121fb3fca6cacb9a/src/lib.rs#L14-L14).
- `Cargo` is a `#[derive(CompositeShell)]` root with `Cargo::metadata(format_version)`, `fmt()`, `clippy()`, `check()`, `test()` and `package()`; each returns that command's `Cargo…Rooted<Cargo>` line, which implements `xccute_contract::CompositeShellCommand` (`argv`, `to_std_command`, `exit_status_of`) and `ValidatedCommand`: [src/cargo_argv.rs L27-L35](https://github.com/jameshuntt/xccute_commands/blob/dd86a32788bec3928c8c4229121fb3fca6cacb9a/src/cargo_argv.rs#L27-L35).
- the six leaves, each value an `OsString`, each with its exit statuses named: metadata `--no-deps --format-version V --manifest-path P`; fmt `--manifest-path`, `-p`…, `--all`, `--check` (1 is "would reformat, or failed"); clippy, check and test `--manifest-path`, `-p`…, `--workspace`, `--features`…, `--all-features`, `--no-default-features`, `--all-targets`, `--lib`, `--bins`, `--tests`; clippy then `--` and `-D LINT`…; test `--doc`; package `--manifest-path`, `-p`…, `--features`…, `--all-features`, `--no-default-features`, `--allow-dirty`, `--list`: [src/cargo_argv.rs L45-L224](https://github.com/jameshuntt/xccute_commands/blob/dd86a32788bec3928c8c4229121fb3fca6cacb9a/src/cargo_argv.rs#L45-L224).
- `validate()` refuses an empty value, `deny` without `separator`, and `test --doc` beside `--all-targets`, `--lib`, `--bins` or `--tests`: [src/cargo_argv.rs L37-L43](https://github.com/jameshuntt/xccute_commands/blob/dd86a32788bec3928c8c4229121fb3fca6cacb9a/src/cargo_argv.rs#L37-L43), [src/cargo_argv.rs L122-L125](https://github.com/jameshuntt/xccute_commands/blob/dd86a32788bec3928c8c4229121fb3fca6cacb9a/src/cargo_argv.rs#L122-L125), [src/cargo_argv.rs L190-L196](https://github.com/jameshuntt/xccute_commands/blob/dd86a32788bec3928c8c4229121fb3fca6cacb9a/src/cargo_argv.rs#L190-L196).

### proof

- every line's exact program and argv, through `argv()` and `to_std_command()`, with the setters called in any order: [tests/cargo_argv.rs L20-L252](https://github.com/jameshuntt/xccute_commands/blob/dd86a32788bec3928c8c4229121fb3fca6cacb9a/tests/cargo_argv.rs#L20-L252).
- shell words (`a; rm -rf /`, `$(touch pwned)`, spaces, quotes) stay one argument each: [tests/cargo_argv.rs L253-L320](https://github.com/jameshuntt/xccute_commands/blob/dd86a32788bec3928c8c4229121fb3fca6cacb9a/tests/cargo_argv.rs#L253-L320).
- the refusals and the named statuses: [tests/cargo_argv.rs L114-L121](https://github.com/jameshuntt/xccute_commands/blob/dd86a32788bec3928c8c4229121fb3fca6cacb9a/tests/cargo_argv.rs#L114-L121), [tests/cargo_argv.rs L210-L223](https://github.com/jameshuntt/xccute_commands/blob/dd86a32788bec3928c8c4229121fb3fca6cacb9a/tests/cargo_argv.rs#L210-L223), [tests/cargo_argv.rs L322-L382](https://github.com/jameshuntt/xccute_commands/blob/dd86a32788bec3928c8c4229121fb3fca6cacb9a/tests/cargo_argv.rs#L322-L382).
- empty package and feature lists add no argument; the order holds whatever order the setters are called in; leading, trailing and inner whitespace is not split or trimmed; a `PathBuf` and a non-UTF-8 value go through as their bytes: tests `empty_groups_add_no_argument`, `every_line_keeps_its_order_whatever_the_setter_order`, `whitespace_is_never_split_or_trimmed`, `paths_go_through_as_given`, `non_utf8_values_stay_bytes` in tests/cargo_argv.rs.
- public API against 0.1.1 (rustdoc JSON, both on simple_impl_derive 0.2.7): 1501 items unchanged, 461 added, all under `cargo_argv`, none removed or changed.
- the packaged crate, built only from crates.io: `cargo test` 26 passed on stable and on 1.85, and on the lowest requirements (simple_impl_derive 0.2.7, xccute_runtime 0.1.1, xccute_contract 0.1.3, simple_impl 0.1.7).

### Cargo.toml

- version 0.1.1 to 0.1.2.
- against the published 0.1.1: xccute_contract 0.1.3 is new (the argv traits `cargo_argv` implements); simple_impl_derive 0.2.1 to 0.2.7, the first that writes each command's `Cargo…Nested` wrapper and the `CommandHelp::help_lines` on `Cargo` and its six commands; xccute_runtime 0.1.0 to 0.1.1; rust-version 1.70 to 1.85, the oldest Rust simple_impl_derive 0.2.4 and later build on.
