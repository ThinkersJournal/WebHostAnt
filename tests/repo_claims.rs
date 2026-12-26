//! Claims the README and the design docs make about files in this repository (the real-account workflow, the real test,
//! the dependency versions and the docs.rs build). Each reads the file itself, so a change that breaks a claim fails here.

use std::fs;

fn read(path: &str) -> String {
    let full = format!("{}/{}", env!("CARGO_MANIFEST_DIR"), path);
    fs::read_to_string(&full).unwrap_or_else(|e| panic!("cannot read {full}: {e}"))
}

/// The lines of a file that are not comments: `#` starts a comment in YAML and TOML, `//` in Rust.
fn code_lines(text: &str, comment: &str) -> Vec<String> {
    text.lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty() && !l.starts_with(comment))
        .collect()
}

/// The version a `name = { version = "x" ...}` or `name = "x"` line in Cargo.toml declares.
fn cargo_version(cargo: &str, name: &str) -> String {
    let line = cargo
        .lines()
        .find(|l| l.trim_start().starts_with(&format!("{name} =")))
        .unwrap_or_else(|| panic!("no `{name}` line in Cargo.toml"));
    let at = line
        .find("version = \"")
        .map(|i| i + "version = \"".len())
        .or_else(|| line.find('"').map(|i| i + 1))
        .unwrap();
    line[at..].split('"').next().unwrap().to_string()
}

#[test]
fn the_real_account_workflow_runs_only_on_manual_dispatch_on_main_in_its_environment() {
    let yml = read(".github/workflows/real-cloudflare.yml");
    let code = code_lines(&yml, "#");
    let all = code.join("\n");
    assert!(
        code.iter().any(|l| l == "workflow_dispatch:"),
        "the workflow must be dispatchable by hand"
    );
    for trigger in ["pull_request", "pull_request_target", "push:", "schedule:"] {
        assert!(
            !all.contains(trigger),
            "the workflow must not be triggered by `{trigger}` (outside comments)"
        );
    }
    assert!(
        all.contains("if: github.ref == 'refs/heads/main'"),
        "the job must run for main only"
    );
    assert!(
        all.contains("environment: real-cloudflare"),
        "the job must run in the real-cloudflare environment"
    );
    assert!(
        all.contains("secrets.CLOUDFLARE_API_TOKEN"),
        "the token is named by its secret"
    );
    assert!(
        all.contains("vars.CLOUDFLARE_ACCOUNT_ID"),
        "the account is named by its variable"
    );
}

#[test]
fn the_real_test_always_compiles_and_runs_it_is_not_ignored_or_behind_a_feature() {
    let code = code_lines(&read("tests/real_cloudflare.rs"), "//").join("\n");
    for hidden in [
        "#[ignore",
        "#![cfg(",
        "#[cfg(feature",
        "#[cfg(not(",
        "#[cfg_attr(",
    ] {
        assert!(
            !code.contains(hidden),
            "tests/real_cloudflare.rs must not contain `{hidden}`"
        );
    }
    assert!(code.contains("#[test]"), "the file must hold a test");
}

#[test]
fn the_readme_names_the_versions_of_secretant_and_configurant_that_cargo_toml_uses() {
    let readme = read("README.md");
    let cargo = read("Cargo.toml");
    for dep in ["secretant", "configurant"] {
        let v = cargo_version(&cargo, dep);
        let line = format!("{dep} = \"{v}\"");
        assert!(
            readme.contains(&line),
            "README.md must say `{line}`, the version Cargo.toml uses"
        );
    }
}

#[test]
fn the_readme_edition_and_minimum_rust_are_the_ones_cargo_toml_declares() {
    let readme = read("README.md");
    let cargo = read("Cargo.toml");
    let edition = cargo_version(&cargo, "edition");
    let rust = cargo_version(&cargo, "rust-version");
    assert!(
        readme.contains(&format!("edition {edition}")),
        "README.md must say `edition {edition}`"
    );
    assert!(
        readme.contains(&format!("declares Rust {rust} as its minimum")),
        "README.md must say it declares Rust {rust} as its minimum"
    );
}

#[test]
fn the_docs_rs_build_turns_every_feature_on() {
    let cargo = read("Cargo.toml");
    let section = cargo
        .split("[package.metadata.docs.rs]")
        .nth(1)
        .expect("a [package.metadata.docs.rs] section");
    let section = section.split("\n[").next().unwrap();
    assert!(
        code_lines(section, "#")
            .iter()
            .any(|l| l == "all-features = true"),
        "docs.rs must build with all-features = true"
    );
}

#[test]
fn every_flag_the_deploy_example_takes_is_described_at_the_top_of_the_file() {
    let source = read("examples/deploy.rs");
    let header: String = source
        .lines()
        .filter(|l| l.starts_with("//!"))
        .collect::<Vec<_>>()
        .join("\n");
    let flags: Vec<&str> = source
        .lines()
        .filter_map(|l| {
            l.trim()
                .strip_prefix('"')?
                .split_once("\" =>")
                .map(|(flag, _)| flag)
        })
        .filter(|f| f.starts_with("--"))
        .collect();
    assert!(
        flags.len() >= 12,
        "the example takes at least twelve flags, found {flags:?}"
    );
    for flag in flags {
        assert!(
            header.contains(flag),
            "examples/deploy.rs takes `{flag}` but its header does not describe it"
        );
    }
}
