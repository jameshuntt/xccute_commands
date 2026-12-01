//! `cargo` as argv: the lines a package check runs, each value its own
//! argument and never a shell string.
//!
//! [`Cargo`] is the root (`#[derive(CompositeShell)]`), each command a
//! `SimpleSubCommand` leaf with its exit statuses named. A line runs through
//! `xccute_contract::CompositeShellCommand`: `to_std_command()` is
//! `Command::new("cargo").args(argv)`, with no `sh -c` anywhere.
//!
//! ```text
//! cargo metadata --no-deps --format-version 1
//! cargo fmt --check
//! cargo clippy --all-targets -- -D warnings
//! cargo check
//! cargo test
//! cargo test --doc
//! cargo package --list
//! ```
//!
//! Arguments come out in the order each struct declares its fields, not the
//! order the setters are called in. Every value is an `OsString` passed
//! through unchanged. `validate()` refuses an empty value, `deny` without
//! `separator`, and `test --doc` beside another target.
//!
//! ```
//! use xccute_commands::cargo_argv::Cargo;
//! use xccute_contract::{CompositeShellCommand, ValidatedCommand};
//!
//! let line = Cargo::test().doc().packages(["my crate"]).manifest_path("w/Cargo.toml");
//! assert_eq!(
//!     line.argv(),
//!     ["test", "--manifest-path", "w/Cargo.toml", "-p", "my crate", "--doc"]
//! );
//! assert_eq!(line.validate(), Ok(()));
//! assert!(Cargo::clippy().deny(["warnings"]).validate().is_err());
//! ```
//!
//! The types live here only, not at the crate root: [`CargoBuilder`](crate::CargoBuilder)
//! is the shell-string builder and stays as it is.

use simple_impl_derive::{CompositeShell, SimpleSubCommand};
use std::ffi::{OsStr, OsString};
use xccute_contract::{CommandValidationError, CommandValidationResult};

/// cargo.
#[derive(CompositeShell, Debug, Clone, Copy, Default)]
#[shell(program = "cargo")]
#[composite(command = "metadata", ty = CargoMetadata, init = "format_version")]
#[composite(command = "fmt", ty = CargoFmt)]
#[composite(command = "clippy", ty = CargoClippy)]
#[composite(command = "check", ty = CargoCheck)]
#[composite(command = "test", ty = CargoTest)]
#[composite(command = "package", ty = CargoPackage)]
pub struct Cargo;

fn nonempty(field: &str, word: &OsStr) -> CommandValidationResult {
    if word.is_empty() {
        Err(CommandValidationError::structural(format!("{field} is empty")).with_field(field))
    } else {
        Ok(())
    }
}

/// `cargo metadata [--no-deps] --format-version V [--manifest-path P]`.
#[allow(clippy::duplicated_attributes)]
#[derive(SimpleSubCommand, Debug, Clone, Default)]
#[subcommand(segment = "metadata")]
#[exit_status(code = 0, word = "metadata written")]
#[exit_status(code = 101, word = "failed")]
pub struct CargoMetadata {
    /// Only the workspace members, not their dependencies.
    #[arg(flag = "--no-deps")]
    pub no_deps: bool,
    /// The output format; cargo knows `1`.
    #[builder(init_required, into)]
    #[arg(kv = "--format-version", each = nonempty)]
    pub format_version: OsString,
    #[builder(into)]
    #[arg(kv = "--manifest-path", each = nonempty)]
    pub manifest_path: Option<OsString>,
}

/// `cargo fmt [--manifest-path P] [-p PACKAGE]... [--all] [--check]`.
///
/// With `--check`, 1 is both "would reformat" and "failed" (a missing
/// manifest, an unknown package, a file that does not parse): cargo fmt
/// gives the two the same code.
#[allow(clippy::duplicated_attributes)]
#[derive(SimpleSubCommand, Debug, Clone, Default)]
#[subcommand(segment = "fmt")]
#[exit_status(code = 0, word = "formatted")]
#[exit_status(code = 1, word = "would reformat, or failed")]
pub struct CargoFmt {
    #[builder(into)]
    #[arg(kv = "--manifest-path", each = nonempty)]
    pub manifest_path: Option<OsString>,
    #[arg(kv = "-p", each = nonempty)]
    pub packages: Vec<OsString>,
    /// Every package, and their local path dependencies.
    #[arg(flag = "--all")]
    pub all: bool,
    /// Report what would change; write nothing.
    #[arg(flag = "--check")]
    pub check: bool,
}

/// `cargo clippy [--manifest-path P] [-p PACKAGE]... [--workspace] [--features F]... [--all-features]
/// [--no-default-features] [--all-targets] [--lib] [--bins] [--tests] [-- [-D LINT]...]`.
///
/// `-D` goes to clippy, not cargo: it comes after `--`, so a `deny` needs `separator`.
#[allow(clippy::duplicated_attributes)]
#[derive(SimpleSubCommand, Debug, Clone, Default)]
#[subcommand(segment = "clippy")]
#[exit_status(code = 0, word = "no lint denied")]
#[exit_status(code = 101, word = "a lint denied, or does not compile")]
pub struct CargoClippy {
    #[builder(into)]
    #[arg(kv = "--manifest-path", each = nonempty)]
    pub manifest_path: Option<OsString>,
    #[arg(kv = "-p", each = nonempty)]
    pub packages: Vec<OsString>,
    #[arg(flag = "--workspace")]
    pub workspace: bool,
    #[arg(kv = "--features", each = nonempty)]
    pub features: Vec<OsString>,
    #[arg(flag = "--all-features")]
    pub all_features: bool,
    #[arg(flag = "--no-default-features")]
    pub no_default_features: bool,
    #[arg(flag = "--all-targets")]
    pub all_targets: bool,
    #[arg(flag = "--lib")]
    pub lib: bool,
    #[arg(flag = "--bins")]
    pub bins: bool,
    #[arg(flag = "--tests")]
    pub tests: bool,
    /// `--`: what follows goes to clippy.
    #[arg(flag = "--")]
    pub separator: bool,
    /// `-D LINT` per lint, after `--`: `deny(["warnings"])`.
    #[arg(kv = "-D", each = nonempty)]
    #[requires("separator")]
    pub deny: Vec<OsString>,
}

/// `cargo check [--manifest-path P] [-p PACKAGE]... [--workspace] [--features F]... [--all-features]
/// [--no-default-features] [--all-targets] [--lib] [--bins] [--tests]`.
#[allow(clippy::duplicated_attributes)]
#[derive(SimpleSubCommand, Debug, Clone, Default)]
#[subcommand(segment = "check")]
#[exit_status(code = 0, word = "compiles")]
#[exit_status(code = 101, word = "does not compile")]
pub struct CargoCheck {
    #[builder(into)]
    #[arg(kv = "--manifest-path", each = nonempty)]
    pub manifest_path: Option<OsString>,
    #[arg(kv = "-p", each = nonempty)]
    pub packages: Vec<OsString>,
    #[arg(flag = "--workspace")]
    pub workspace: bool,
    #[arg(kv = "--features", each = nonempty)]
    pub features: Vec<OsString>,
    #[arg(flag = "--all-features")]
    pub all_features: bool,
    #[arg(flag = "--no-default-features")]
    pub no_default_features: bool,
    #[arg(flag = "--all-targets")]
    pub all_targets: bool,
    #[arg(flag = "--lib")]
    pub lib: bool,
    #[arg(flag = "--bins")]
    pub bins: bool,
    #[arg(flag = "--tests")]
    pub tests: bool,
}

/// `cargo test [--manifest-path P] [-p PACKAGE]... [--workspace] [--features F]... [--all-features]
/// [--no-default-features] [--all-targets] [--lib] [--bins] [--tests] [--doc]`.
///
/// cargo refuses `--doc` beside any other target (`--all-targets`, `--lib`, `--bins`, `--tests`).
#[allow(clippy::duplicated_attributes)]
#[derive(SimpleSubCommand, Debug, Clone, Default)]
#[subcommand(segment = "test")]
#[exit_status(code = 0, word = "passed")]
#[exit_status(code = 101, word = "a test failed, or does not compile")]
pub struct CargoTest {
    #[builder(into)]
    #[arg(kv = "--manifest-path", each = nonempty)]
    pub manifest_path: Option<OsString>,
    #[arg(kv = "-p", each = nonempty)]
    pub packages: Vec<OsString>,
    #[arg(flag = "--workspace")]
    pub workspace: bool,
    #[arg(kv = "--features", each = nonempty)]
    pub features: Vec<OsString>,
    #[arg(flag = "--all-features")]
    pub all_features: bool,
    #[arg(flag = "--no-default-features")]
    pub no_default_features: bool,
    #[arg(flag = "--all-targets")]
    pub all_targets: bool,
    #[arg(flag = "--lib")]
    pub lib: bool,
    #[arg(flag = "--bins")]
    pub bins: bool,
    #[arg(flag = "--tests")]
    pub tests: bool,
    /// The documentation tests only.
    #[arg(flag = "--doc")]
    #[conflicts_with("all_targets")]
    #[conflicts_with("lib")]
    #[conflicts_with("bins")]
    #[conflicts_with("tests")]
    pub doc: bool,
}

/// `cargo package [--manifest-path P] [-p PACKAGE]... [--features F]... [--all-features]
/// [--no-default-features] [--allow-dirty] [--list]`.
#[allow(clippy::duplicated_attributes)]
#[derive(SimpleSubCommand, Debug, Clone, Default)]
#[subcommand(segment = "package")]
#[exit_status(code = 0, word = "packaged or listed")]
#[exit_status(code = 101, word = "failed")]
pub struct CargoPackage {
    #[builder(into)]
    #[arg(kv = "--manifest-path", each = nonempty)]
    pub manifest_path: Option<OsString>,
    #[arg(kv = "-p", each = nonempty)]
    pub packages: Vec<OsString>,
    #[arg(kv = "--features", each = nonempty)]
    pub features: Vec<OsString>,
    #[arg(flag = "--all-features")]
    pub all_features: bool,
    #[arg(flag = "--no-default-features")]
    pub no_default_features: bool,
    /// Uncommitted changes in the working tree are allowed.
    #[arg(flag = "--allow-dirty")]
    pub allow_dirty: bool,
    /// Print the files the package holds; make no package.
    #[arg(flag = "--list")]
    pub list: bool,
}
