use super::{ResolvedOptions, build_credential_output, unix_str_to_rfc3339};
use crate::cli::{Cli, Command};
use crate::config::Configure;
use clap::Parser;
use serde_json::json;
use type_safe_onepassword_sdk_unofficial::{
    FieldId, Item, ItemCategory, ItemField, ItemFieldType, ItemId, SecretString, VaultId,
};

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

fn item_with_fields(fields: Vec<ItemField>) -> Item {
    let timestamp = "2026-01-01T00:00:00Z";
    Item {
        id: ItemId::new("test-item"),
        title: "AWS test credentials".into(),
        category: ItemCategory::ApiCredentials,
        vault_id: VaultId::new("test-vault"),
        fields,
        sections: Vec::new(),
        notes: SecretString::new(""),
        tags: Vec::new(),
        websites: Vec::new(),
        version: 1,
        files: Vec::new(),
        document: None,
        created_at: timestamp.parse().unwrap(),
        updated_at: timestamp.parse().unwrap(),
    }
}

fn field(title: &str, field_type: ItemFieldType, value: &str) -> ItemField {
    ItemField::new(
        FieldId::new(title),
        title,
        field_type,
        SecretString::new(value),
    )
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
fn serializes_item_fields_with_aws_field_names() {
    use ItemFieldType::{Concealed, Text};

    let item = item_with_fields(vec![
        field("access_key_id", Text, "test-access-key"),
        field("secret_access_key", Concealed, "test-secret-key"),
        field("session_token", Concealed, "test-session-token"),
        field("expiration", Text, " 1893456000\n"),
        field("account_id", Text, "012345678901"),
    ]);
    let output = build_credential_output(&item).unwrap();

    assert_eq!(
        serde_json::to_value(output).unwrap(),
        json!({
            "Version": 1,
            "AccessKeyId": "test-access-key",
            "SecretAccessKey": "test-secret-key",
            "SessionToken": "test-session-token",
            "Expiration": "2030-01-01T00:00:00Z",
            "AccountId": "012345678901",
        })
    );
}

#[test]
fn credential_output_borrows_secret_from_item() {
    let item = item_with_fields(vec![field(
        "secret_access_key",
        ItemFieldType::Concealed,
        "test-secret-key",
    )]);
    let original = item.fields[0].value.expose_secret();

    let output = build_credential_output(&item).unwrap();

    assert!(std::ptr::eq(output.secret_access_key.unwrap(), original));
}

#[test]
fn uses_first_supported_field_with_matching_title() {
    use ItemFieldType::{Concealed, Date, Text};

    let item = item_with_fields(vec![
        field("access_key_id", Date, "unsupported"),
        field("access_key_id", Text, "first-access-key"),
        field("access_key_id", Concealed, "second-access-key"),
    ]);

    let output = build_credential_output(&item).unwrap();

    assert_eq!(output.access_key_id, Some("first-access-key"));
}

#[test]
fn omits_missing_fields_and_ignores_unsupported_types() {
    let item = item_with_fields(vec![
        field("access_key_id", ItemFieldType::Text, "test-access-key"),
        field(
            "secret_access_key",
            ItemFieldType::Concealed,
            "test-secret-key",
        ),
        field("expiration", ItemFieldType::Date, "not a Unix timestamp"),
        field("unrelated", ItemFieldType::Text, "ignored"),
    ]);
    let output = build_credential_output(&item).unwrap();

    assert_eq!(
        serde_json::to_value(output).unwrap(),
        json!({
            "Version": 1,
            "AccessKeyId": "test-access-key",
            "SecretAccessKey": "test-secret-key",
        })
    );
}

#[test]
fn rejects_invalid_expiration_in_an_item() {
    for (value, expected) in [
        ("tomorrow", "failed to convert unixtime str to unixtime int"),
        (
            "9223372036854775807",
            "failed to convert unixtime int to datetime",
        ),
    ] {
        let item = item_with_fields(vec![field("expiration", ItemFieldType::Text, value)]);
        let error = build_credential_output(&item).unwrap_err();

        assert!(error.starts_with(expected), "{value:?}: {error}");
    }
}

#[test]
fn formats_unix_epoch_and_pre_epoch_timestamps() {
    assert_eq!(unix_str_to_rfc3339("0").unwrap(), "1970-01-01T00:00:00Z");
    assert_eq!(unix_str_to_rfc3339("-1").unwrap(), "1969-12-31T23:59:59Z");
}
