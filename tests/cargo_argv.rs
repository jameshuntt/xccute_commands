//! cargo as argv, the exact program and arguments every line gives.

use std::ffi::OsString;
use xccute_commands::cargo_argv::Cargo;
use xccute_contract::{CompositeShellCommand, ValidatedCommand};

fn assert_argv<T: CompositeShellCommand + ValidatedCommand>(line: T, expected: &[&str]) {
    assert_eq!(line.program(), "cargo");
    let expected: Vec<OsString> = expected.iter().map(OsString::from).collect();
    assert_eq!(line.argv(), expected);
    let command = line.to_std_command();
    assert_eq!(command.get_program(), "cargo");
    assert_eq!(
        command.get_args().map(OsString::from).collect::<Vec<_>>(),
        expected
    );
    assert_eq!(line.validate(), Ok(()));
}

#[test]
fn metadata_lines() {
    assert_argv(Cargo::metadata("1"), &["metadata", "--format-version", "1"]);
    assert_argv(
        Cargo::metadata("1").no_deps(),
        &["metadata", "--no-deps", "--format-version", "1"],
    );
    assert_argv(
        Cargo::metadata("1")
            .no_deps()
            .manifest_path("crate/Cargo.toml"),
        &[
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--manifest-path",
            "crate/Cargo.toml",
        ],
    );
}

#[test]
fn fmt_lines() {
    assert_argv(Cargo::fmt(), &["fmt"]);
    assert_argv(Cargo::fmt().check(), &["fmt", "--check"]);
    assert_argv(
        Cargo::fmt()
            .manifest_path("w/Cargo.toml")
            .packages(["a", "b"])
            .all()
            .check(),
        &[
            "fmt",
            "--manifest-path",
            "w/Cargo.toml",
            "-p",
            "a",
            "-p",
            "b",
            "--all",
            "--check",
        ],
    );
}

#[test]
fn clippy_lines_put_the_lints_last() {
    assert_argv(Cargo::clippy(), &["clippy"]);
    assert_argv(
        Cargo::clippy().separator().deny(["warnings"]),
        &["clippy", "--", "-D", "warnings"],
    );
    // the setters called in any order: `-- -D ...` still comes after everything cargo reads
    assert_argv(
        Cargo::clippy()
            .deny(["warnings", "clippy::all"])
            .separator()
            .tests()
            .bins()
            .lib()
            .all_targets()
            .no_default_features()
            .all_features()
            .features(["f1", "f2"])
            .workspace()
            .packages(["p"])
            .manifest_path("w/Cargo.toml"),
        &[
            "clippy",
            "--manifest-path",
            "w/Cargo.toml",
            "-p",
            "p",
            "--workspace",
            "--features",
            "f1",
            "--features",
            "f2",
            "--all-features",
            "--no-default-features",
            "--all-targets",
            "--lib",
            "--bins",
            "--tests",
            "--",
            "-D",
            "warnings",
            "-D",
            "clippy::all",
        ],
    );
}

#[test]
fn clippy_deny_needs_the_separator() {
    let line = Cargo::clippy().deny(["warnings"]);
    let error = line.validate().unwrap_err();
    assert_eq!(error.field(), Some("deny"));
    assert_eq!(error.rule(), Some("requires"));
}

#[test]
fn check_lines() {
    assert_argv(Cargo::check(), &["check"]);
    assert_argv(
        Cargo::check()
            .manifest_path("w/Cargo.toml")
            .packages(["p"])
            .workspace()
            .features(["f"])
            .all_features()
            .no_default_features()
            .all_targets()
            .lib()
            .bins()
            .tests(),
        &[
            "check",
            "--manifest-path",
            "w/Cargo.toml",
            "-p",
            "p",
            "--workspace",
            "--features",
            "f",
            "--all-features",
            "--no-default-features",
            "--all-targets",
            "--lib",
            "--bins",
            "--tests",
        ],
    );
}

#[test]
fn test_lines() {
    assert_argv(Cargo::test(), &["test"]);
    assert_argv(Cargo::test().doc(), &["test", "--doc"]);
    assert_argv(
        Cargo::test()
            .manifest_path("w/Cargo.toml")
            .packages(["p"])
            .features(["f"])
            .no_default_features()
            .doc(),
        &[
            "test",
            "--manifest-path",
            "w/Cargo.toml",
            "-p",
            "p",
            "--features",
            "f",
            "--no-default-features",
            "--doc",
        ],
    );
    assert_argv(
        Cargo::test()
            .manifest_path("w/Cargo.toml")
            .packages(["p"])
            .workspace()
            .features(["f"])
            .all_features()
            .no_default_features()
            .all_targets()
            .lib()
            .bins()
            .tests(),
        &[
            "test",
            "--manifest-path",
            "w/Cargo.toml",
            "-p",
            "p",
            "--workspace",
            "--features",
            "f",
            "--all-features",
            "--no-default-features",
            "--all-targets",
            "--lib",
            "--bins",
            "--tests",
        ],
    );
}

#[test]
fn test_doc_refuses_another_target() {
    for line in [
        Cargo::test().doc().all_targets(),
        Cargo::test().doc().lib(),
        Cargo::test().doc().bins(),
        Cargo::test().doc().tests(),
    ] {
        let error = line.validate().unwrap_err();
        assert_eq!(error.field(), Some("doc"));
        assert_eq!(error.rule(), Some("conflicts_with"));
    }
}

#[test]
fn package_lines() {
    assert_argv(Cargo::package(), &["package"]);
    assert_argv(Cargo::package().list(), &["package", "--list"]);
    assert_argv(
        Cargo::package()
            .manifest_path("w/Cargo.toml")
            .packages(["p"])
            .features(["f"])
            .all_features()
            .no_default_features()
            .allow_dirty()
            .list(),
        &[
            "package",
            "--manifest-path",
            "w/Cargo.toml",
            "-p",
            "p",
            "--features",
            "f",
            "--all-features",
            "--no-default-features",
            "--allow-dirty",
            "--list",
        ],
    );
}

#[test]
fn shell_words_stay_one_argument() {
    let hostile = [
        "dir with spaces/Cargo.toml",
        "a; rm -rf /",
        "$(touch pwned)",
        "`id`",
        "it's \"quoted\"",
        "a && b || c",
        "*.rs",
        "x | y > z",
    ];
    for value in hostile {
        assert_argv(
            Cargo::metadata("1").manifest_path(value),
            &[
                "metadata",
                "--format-version",
                "1",
                "--manifest-path",
                value,
            ],
        );
        assert_argv(
            Cargo::fmt().manifest_path(value).packages([value]).check(),
            &["fmt", "--manifest-path", value, "-p", value, "--check"],
        );
        assert_argv(
            Cargo::clippy()
                .manifest_path(value)
                .features([value])
                .separator()
                .deny([value]),
            &[
                "clippy",
                "--manifest-path",
                value,
                "--features",
                value,
                "--",
                "-D",
                value,
            ],
        );
        assert_argv(
            Cargo::check().packages([value]).features([value]),
            &["check", "-p", value, "--features", value],
        );
        assert_argv(
            Cargo::test().manifest_path(value).features([value]).doc(),
            &[
                "test",
                "--manifest-path",
                value,
                "--features",
                value,
                "--doc",
            ],
        );
        assert_argv(
            Cargo::package()
                .manifest_path(value)
                .packages([value])
                .list(),
            &["package", "--manifest-path", value, "-p", value, "--list"],
        );
    }
}

#[test]
fn empty_groups_add_no_argument() {
    let none: [&str; 0] = [];
    assert_argv(Cargo::fmt().packages(none), &["fmt"]);
    assert_argv(Cargo::check().packages(none).features(none), &["check"]);
    assert_argv(
        Cargo::test().packages(none).features(none).doc(),
        &["test", "--doc"],
    );
    assert_argv(
        Cargo::package().packages(none).features(none).list(),
        &["package", "--list"],
    );
    // the separator with no lint is `--` alone, at the end
    assert_argv(
        Cargo::clippy().separator().deny(none).all_targets(),
        &["clippy", "--all-targets", "--"],
    );
}

#[test]
fn every_line_keeps_its_order_whatever_the_setter_order() {
    assert_eq!(
        Cargo::check()
            .tests()
            .features(["f"])
            .packages(["p"])
            .manifest_path("w/Cargo.toml")
            .argv(),
        Cargo::check()
            .manifest_path("w/Cargo.toml")
            .packages(["p"])
            .features(["f"])
            .tests()
            .argv(),
    );
    assert_eq!(
        Cargo::test()
            .doc()
            .packages(["a", "b"])
            .manifest_path("m")
            .argv(),
        Cargo::test()
            .manifest_path("m")
            .packages(["a", "b"])
            .doc()
            .argv(),
    );
    assert_eq!(
        Cargo::package().list().allow_dirty().packages(["p"]).argv(),
        Cargo::package().packages(["p"]).allow_dirty().list().argv(),
    );
    assert_eq!(
        Cargo::metadata("1").manifest_path("m").no_deps().argv(),
        Cargo::metadata("1").no_deps().manifest_path("m").argv(),
    );
    // repeated values keep the order they were given in
    assert_argv(
        Cargo::fmt().packages(["b", "a"]).packages(["c"]),
        &["fmt", "-p", "b", "-p", "a", "-p", "c"],
    );
}

#[test]
fn whitespace_is_never_split_or_trimmed() {
    for value in [" lead", "trail ", "a\tb", "a\nb", "two  spaces"] {
        assert_argv(
            Cargo::test().packages([value]).features([value]),
            &["test", "-p", value, "--features", value],
        );
    }
}

#[test]
fn paths_go_through_as_given() {
    let manifest = std::path::PathBuf::from("dir with spaces").join("Cargo.toml");
    let line = Cargo::check().manifest_path(manifest.clone());
    assert_eq!(
        line.argv(),
        [
            OsString::from("check"),
            OsString::from("--manifest-path"),
            manifest.into_os_string(),
        ]
    );
}

#[cfg(unix)]
#[test]
fn non_utf8_values_stay_bytes() {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let raw = OsString::from_vec(b"crate-\xff\xfe/Cargo.toml".to_vec());
    let line = Cargo::package()
        .manifest_path(raw.clone())
        .packages([raw.clone()])
        .list();
    let argv = line.argv();
    assert_eq!(
        argv,
        [
            OsString::from("package"),
            OsString::from("--manifest-path"),
            raw.clone(),
            OsString::from("-p"),
            raw.clone(),
            OsString::from("--list"),
        ]
    );
    assert_eq!(argv[2].as_bytes(), b"crate-\xff\xfe/Cargo.toml");
    let command = line.to_std_command();
    assert_eq!(command.get_program(), "cargo");
    assert_eq!(command.get_args().nth(2), Some(raw.as_os_str()));
    assert_eq!(line.validate(), Ok(()));
}

#[test]
fn empty_values_are_refused() {
    assert_eq!(
        Cargo::metadata("").validate().unwrap_err().field(),
        Some("format_version")
    );
    assert_eq!(
        Cargo::check()
            .manifest_path("")
            .validate()
            .unwrap_err()
            .field(),
        Some("manifest_path")
    );
    assert_eq!(
        Cargo::fmt().packages([""]).validate().unwrap_err().field(),
        Some("packages")
    );
}

#[test]
fn exit_statuses_are_named() {
    let fmt = Cargo::fmt().check();
    assert_eq!(
        fmt.exit_status_of(Some(0)).map(|s| (s.word, s.accepted)),
        Some(("formatted", true))
    );
    assert_eq!(
        fmt.exit_status_of(Some(1)).map(|s| (s.word, s.accepted)),
        Some(("would reformat, or failed", false))
    );

    let clippy = Cargo::clippy().separator().deny(["warnings"]);
    assert_eq!(
        clippy.exit_status_of(Some(0)).map(|s| (s.word, s.accepted)),
        Some(("no lint denied", true))
    );
    assert_eq!(
        clippy
            .exit_status_of(Some(101))
            .map(|s| (s.word, s.accepted)),
        Some(("a lint denied, or does not compile", false))
    );
    assert_eq!(
        Cargo::check().exit_status_of(Some(101)).map(|s| s.word),
        Some("does not compile")
    );
    assert_eq!(
        Cargo::test().exit_status_of(Some(101)).map(|s| s.word),
        Some("a test failed, or does not compile")
    );
    assert_eq!(
        Cargo::metadata("1").exit_status_of(Some(0)).map(|s| s.word),
        Some("metadata written")
    );
    assert_eq!(
        Cargo::package().exit_status_of(Some(101)).map(|s| s.word),
        Some("failed")
    );
    assert_eq!(Cargo::check().exit_status_of(None), None);
}
