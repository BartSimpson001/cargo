use crate::prelude::*;
use cargo_test_support::project;
use cargo_test_support::registry::Package;
use cargo_test_support::str;

#[cargo_test]
fn unused_normal_dep() {
    Package::new("used_dep", "0.1.0").publish();
    Package::new("unused_dep", "0.1.0").publish();

    let p = project()
        .file(
            "Cargo.toml",
            r#"
            [package]
            name = "foo"
            version = "0.1.0"
            edition = "2021"

            [dependencies]
            used_dep = "0.1.0"
            unused_dep = "0.1.0"
            "#,
        )
        .file(
            "src/main.rs",
            r#"
            use used_dep as _;
            fn main() {}
            "#,
        )
        .build();

    p.cargo("unused")
        .with_stdout_data(str![[r#"
foo: unused_dep 0.1.0 (dependencies)

"#]])
        .run();
}

#[cargo_test]
fn no_unused_deps() {
    Package::new("used_dep", "0.1.0").publish();

    let p = project()
        .file(
            "Cargo.toml",
            r#"
            [package]
            name = "foo"
            version = "0.1.0"
            edition = "2021"

            [dependencies]
            used_dep = "0.1.0"
            "#,
        )
        .file(
            "src/main.rs",
            r#"
            use used_dep as _;
            fn main() {}
            "#,
        )
        .build();

    p.cargo("unused")
        .with_stdout_data("")
        .with_stderr_contains("[FINISHED] no unused dependencies found")
        .run();
}

#[cargo_test]
fn unused_build_dep_with_build_rs() {
    Package::new("unused_build", "0.1.0").publish();

    let p = project()
        .file(
            "Cargo.toml",
            r#"
            [package]
            name = "foo"
            version = "0.1.0"
            edition = "2021"

            [build-dependencies]
            unused_build = "0.1.0"
            "#,
        )
        .file("build.rs", "fn main() {}")
        .file("src/main.rs", "fn main() {}")
        .build();

    p.cargo("unused")
        .with_stdout_data(str![[r#"
foo: unused_build 0.1.0 (build-dependencies)

"#]])
        .run();
}

#[cargo_test]
fn unused_build_dep_without_build_rs() {
    Package::new("unused_build", "0.1.0").publish();

    let p = project()
        .file(
            "Cargo.toml",
            r#"
            [package]
            name = "foo"
            version = "0.1.0"
            edition = "2021"

            [build-dependencies]
            unused_build = "0.1.0"
            "#,
        )
        .file("src/main.rs", "fn main() {}")
        .build();

    p.cargo("unused")
        .with_stdout_data(str![[r#"
foo: unused_build ^0.1.0 (build-dependencies)

"#]])
        .run();
}

#[cargo_test]
fn fix_removes_unused_dep() {
    Package::new("used_dep", "0.1.0").publish();
    Package::new("unused_dep", "0.1.0").publish();

    let p = project()
        .file(
            "Cargo.toml",
            r#"
            [package]
            name = "foo"
            version = "0.1.0"
            edition = "2021"

            [dependencies]
            used_dep = "0.1.0"
            unused_dep = "0.1.0"
            "#,
        )
        .file(
            "src/main.rs",
            r#"
            use used_dep as _;
            fn main() {}
            "#,
        )
        .build();

    p.cargo("unused --fix").run();

    let manifest = p.read_file("Cargo.toml");
    assert!(manifest.contains("used_dep"));
    assert!(!manifest.contains("unused_dep"));
}

#[cargo_test]
fn fix_dry_run_leaves_manifest_unchanged() {
    Package::new("unused_dep", "0.1.0").publish();

    let original_toml = r#"
[package]
name = "foo"
version = "0.1.0"
edition = "2021"

[dependencies]
unused_dep = "0.1.0"
"#;

    let p = project()
        .file("Cargo.toml", original_toml)
        .file("src/main.rs", "fn main() {}")
        .build();

    p.cargo("unused --fix --dry-run").run();

    assert_eq!(p.read_file("Cargo.toml"), original_toml);
}

#[cargo_test]
fn workspace_unused_deps() {
    Package::new("unused_a", "0.1.0").publish();
    Package::new("unused_b", "0.2.0").publish();

    let p = project()
        .file(
            "Cargo.toml",
            r#"
            [workspace]
            resolver = "2"
            members = ["a", "b"]
            "#,
        )
        .file(
            "a/Cargo.toml",
            r#"
            [package]
            name = "a"
            version = "0.1.0"
            edition = "2021"

            [dependencies]
            unused_a = "0.1.0"
            "#,
        )
        .file("a/src/lib.rs", "")
        .file(
            "b/Cargo.toml",
            r#"
            [package]
            name = "b"
            version = "0.1.0"
            edition = "2021"

            [dependencies]
            unused_b = "0.2.0"
            "#,
        )
        .file("b/src/lib.rs", "")
        .build();

    p.cargo("unused --workspace")
        .with_stdout_data(str![[r#"
a: unused_a 0.1.0 (dependencies)
b: unused_b 0.2.0 (dependencies)

"#]])
        .run();
}

#[cargo_test]
fn renamed_dependency() {
    Package::new("real_pkg", "0.1.0").publish();

    let p = project()
        .file(
            "Cargo.toml",
            r#"
            [package]
            name = "foo"
            version = "0.1.0"
            edition = "2021"

            [dependencies]
            my_alias = { package = "real_pkg", version = "0.1.0" }
            "#,
        )
        .file("src/main.rs", "fn main() {}")
        .build();

    p.cargo("unused --fix")
        .with_stdout_data(str![[r#"
foo: my_alias 0.1.0 (dependencies)

"#]])
        .run();

    assert!(!p.read_file("Cargo.toml").contains("my_alias"));
}
