use super::{CredentialOutput, ResolvedOptions};
use crate::cli::{Cli, Command};
use crate::config::Configure;
use clap::Parser;
use serde_json::json;

const CONFIG: &str = r#"
[[alias]]
name = "work-backup"
account_id = "backup-account"
vault_id = "backup-vault"
item_id = "backup-item"

[[alias]]
name = "work"
account_id = "alias-account"
vault_id = "alias-vault"
item_id = "alias-item"

[[alias]]
name = "partial"
vault_id = "partial-vault"
"#;

fn resolve(args: &[&str]) -> Result<ResolvedOptions, String> {
    let config = toml::from_str::<Configure>(CONFIG).unwrap();
    let cli = Cli::try_parse_from(
        ["credential-provider", "get"]
            .into_iter()
            .chain(args.iter().copied()),
    )
    .unwrap();
    let Command::Get(args) = cli.command else {
        panic!("expected the get command");
    };
    args.resolve_options(&config)
}

impl ResolvedOptions {
    fn ids(&self) -> (&str, &str, &str) {
        (&self.account_id, &self.vault_id, &self.item_id)
    }
}

#[test]
fn resolves_ids_from_the_matching_alias() {
    let options = resolve(&["--alias-name", "work"]).unwrap();

    assert_eq!(
        options.ids(),
        ("alias-account", "alias-vault", "alias-item")
    );
}

#[test]
fn each_explicit_id_takes_precedence_over_the_alias() {
    for (flag, id, expected) in [
        (
            "--account-id",
            "cli-account",
            ("cli-account", "alias-vault", "alias-item"),
        ),
        (
            "--vault-id",
            "cli-vault",
            ("alias-account", "cli-vault", "alias-item"),
        ),
        (
            "--item-id",
            "cli-item",
            ("alias-account", "alias-vault", "cli-item"),
        ),
    ] {
        let options = resolve(&["--alias-name", "work", flag, id]).unwrap();

        assert_eq!(options.ids(), expected, "{flag}");
    }
}

#[test]
fn explicit_ids_fill_in_a_partial_alias() {
    let options = resolve(&[
        "--alias-name",
        "partial",
        "--account-id",
        "cli-account",
        "--item-id",
        "cli-item",
    ])
    .unwrap();

    assert_eq!(options.ids(), ("cli-account", "partial-vault", "cli-item"));
}

#[test]
fn all_explicit_ids_work_without_a_matching_alias() {
    let args = [
        "--account-id",
        "cli-account",
        "--vault-id",
        "cli-vault",
        "--item-id",
        "cli-item",
    ];
    let options = resolve(&args).unwrap();
    assert_eq!(options.ids(), ("cli-account", "cli-vault", "cli-item"));

    let args = [args.as_slice(), &["--alias-name", "unknown"]].concat();
    let options = resolve(&args).unwrap();
    assert_eq!(options.ids(), ("cli-account", "cli-vault", "cli-item"));
}

#[test]
fn unknown_alias_reports_only_missing_ids() {
    let error = resolve(&["--alias-name", "unknown", "--vault-id", "cli-vault"])
        .err()
        .expect("expected missing IDs");

    assert!(error.ends_with("(missing: account_id, item_id)"), "{error}");
}

#[test]
fn serializes_credential_output_with_aws_field_names() {
    let output = CredentialOutput {
        version: 1,
        access_key_id: Some("test-access-key".into()),
        secret_access_key: Some("test-secret-key".into()),
        session_token: Some("test-session-token".into()),
        expiration: Some("2030-01-01T00:00:00Z".into()),
    };

    assert_eq!(
        serde_json::to_value(output).unwrap(),
        json!({
            "Version": 1,
            "AccessKeyId": "test-access-key",
            "SecretAccessKey": "test-secret-key",
            "SessionToken": "test-session-token",
            "Expiration": "2030-01-01T00:00:00Z",
        })
    );
}

#[test]
fn omits_absent_credential_output_fields() {
    let output = CredentialOutput {
        version: 1,
        access_key_id: None,
        secret_access_key: None,
        session_token: None,
        expiration: None,
    };

    assert_eq!(serde_json::to_value(output).unwrap(), json!({"Version": 1}));
}
