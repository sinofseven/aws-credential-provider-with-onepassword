#![cfg(unix)]

use std::fs;
use std::path::PathBuf;
use std::process::{self, Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

struct TestHome(PathBuf);

impl TestHome {
    fn new() -> Self {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let path = std::env::temp_dir().join(format!(
            "aws-credential-provider-test-{}-{}-{}",
            process::id(),
            timestamp.as_nanos(),
            NEXT_ID.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn config_path(&self) -> PathBuf {
        self.0
            .join(".config/aws-credential-provider-with-onepassword/config.toml")
    }

    fn write_config(&self, contents: &str) {
        let path = self.config_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!(
            "CARGO_BIN_EXE_aws-credential-provider-with-onepassword"
        ))
        .args(args)
        .env("HOME", &self.0)
        .output()
        .unwrap()
    }
}

impl Drop for TestHome {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn assert_cli_error(output: Output, expected: &str) {
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(output.stdout.is_empty(), "expected no stdout");
    assert!(stderr.contains(expected), "{stderr}");
}

#[test]
fn config_path_prints_the_path_under_home() {
    let home = TestHome::new();

    let output = home.run(&["config", "path"]);

    assert!(output.status.success(), "{:?}", output);
    assert!(output.stderr.is_empty());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout, format!("{}\n", home.config_path().display()));
}

#[test]
fn get_with_no_config_reports_all_missing_ids() {
    let home = TestHome::new();

    assert_cli_error(
        home.run(&["get"]),
        "(missing: account_id, vault_id, item_id)",
    );
}

#[test]
fn get_reads_alias_from_the_config_file() {
    let home = TestHome::new();
    home.write_config(
        r#"
[[alias]]
name = "work"
account_id = "alias-account"
"#,
    );

    let output = home.run(&["get", "--alias-name", "work", "--item-id", "cli-item"]);

    assert_cli_error(output, "(missing: vault_id)");
}

#[test]
fn get_reports_invalid_toml() {
    let home = TestHome::new();
    home.write_config("[[alias]\n");

    assert_cli_error(home.run(&["get"]), "failed to deserialize config file");
}

#[test]
fn get_reports_alias_with_an_invalid_id_type() {
    let home = TestHome::new();
    home.write_config(
        r#"
[[alias]]
name = "work"
account_id = 123
"#,
    );

    assert_cli_error(
        home.run(&["get", "--alias-name", "work"]),
        "failed to deserialize config file",
    );
}

#[test]
fn get_reports_config_read_errors() {
    let home = TestHome::new();
    fs::create_dir_all(home.config_path()).unwrap();

    assert_cli_error(home.run(&["get"]), "failed to config file");
}

#[test]
fn get_reports_when_a_config_parent_is_a_file() {
    let home = TestHome::new();
    fs::write(home.0.join(".config"), "").unwrap();

    assert_cli_error(home.run(&["get"]), "failed to config file");
}
