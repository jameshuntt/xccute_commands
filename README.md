# xccute_commands

Typed builders for the shell commands people actually run.

```rust
use xccute_commands::{fs::LsBuilder, net::CurlBuilder, proc::KillBuilder, user::SudoBuilder};
use xccute_runtime::ShellCommand;

assert_eq!(LsBuilder::new().long().all().target("/tmp").build(), "ls -l -a /tmp");
assert_eq!(KillBuilder::new().signal("9").pid(1234).build(), "kill -9 1234");
assert_eq!(
    CurlBuilder::new("https://example.invalid").silent().header("Accept: application/json").build(),
    "curl -s -H 'Accept: application/json' https://example.invalid"
);
assert_eq!(
    SudoBuilder::new("systemctl status app").user("root").build(),
    "sudo -u root systemctl status app"
);
```

Every builder is a struct: `new()` takes what the command cannot run without,
a setter per option, and `build()` from `xccute_runtime::ShellCommand`
renders the command line. `to_command()` wraps it in `sh -c`; for untrusted
values use the argv commands of `xccute_contract` instead.

| family | commands |
|---|---|
| `fs` | cd, chmod, chown, cp, df, du, echo, file, ln, ls, mkdir, mv, nano, rm, rmdir, stat, touch |
| `net` | curl, ftp, ip, nc, netstat, ping, rsync, scp, sftp, ss, telnet, wget |
| `proc` | htop, id, kill, pgrep, pkill, ps, ps aux \| grep, top, uptime, w, who |
| `user` | adduser, groupadd, passwd, su, sudo, useradd, usermod, visudo |
| `utilscript` | awk, cut, grep, head, sed, sort, tail, tee, uniq, wc, xargs |
| `shell` | bash, sh, zsh |
| `third_party`, `cargo`, `psql` | git, cargo, psql |
| `cargo_argv` | cargo metadata, fmt, clippy, check, test, package, as argv |

Each builder is `#[derive(SimpleImpl)]` from
[`simple_impl_derive`](https://crates.io/crates/simple_impl_derive): the
struct's attributes are the whole definition, and a test per family pins
the exact string every builder renders.

`cargo_argv` is the one family that never renders a string: `Cargo` is a
`#[derive(CompositeShell)]` root and each command a `SimpleSubCommand` leaf
with its exit statuses named, run as `Command::new("cargo").args(argv)`
through `xccute_contract::CompositeShellCommand`, each value its own
argument. Its types are reached by their module path only.

```rust
use xccute_commands::cargo_argv::Cargo;
use xccute_contract::{CompositeShellCommand, ValidatedCommand};

let line = Cargo::clippy().all_targets().separator().deny(["warnings"]);
assert_eq!(line.argv(), ["clippy", "--all-targets", "--", "-D", "warnings"]);

// the program is `cargo`; each value is one argument, spaces and all
let check = Cargo::check().manifest_path("my crate/Cargo.toml").packages(["a", "b"]);
let command = check.to_std_command();
assert_eq!(command.get_program(), "cargo");
assert_eq!(
    command.get_args().collect::<Vec<_>>(),
    ["check", "--manifest-path", "my crate/Cargo.toml", "-p", "a", "-p", "b"]
);

// an empty value, `-D` without `--`, or `test --doc` beside another target is refused
assert!(Cargo::check().packages([""]).validate().is_err());
assert!(Cargo::clippy().deny(["warnings"]).validate().is_err());
assert!(Cargo::test().doc().lib().validate().is_err());
```

The arguments come out in the order the struct declares them, whatever order
the setters are called in. For fmt, clippy, check, test and package that is
`--manifest-path`, `-p` per package, `--workspace`, the feature flags, the
target flags, then clippy's `--` and `-D` per lint last; metadata is
`--no-deps --format-version V --manifest-path P`. Values are
`OsString`s and go through unchanged: a path that is not UTF-8 stays its
bytes, and nothing is split, quoted or trimmed. `metadata` takes its
`--format-version` value in `Cargo::metadata("1")`. `to_std_command()` does
not validate; `xccute_contract::ValidatedCompositeShellCommand::to_validated_std_command()`
validates first and returns the refusal instead of a `Command`.

## Releasing

Bump `version` in Cargo.toml, add a dated `## <version> (YYYY-MM-DD)` entry to CHANGELOG.md, and push to
`main`. CI (.github/workflows/ci.yml) runs the tests and clippy, then publishes that version to crates.io.

## License

MIT OR Apache-2.0.
