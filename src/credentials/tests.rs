use super::{CredentialOutput, unix_str_to_rfc3339};
use serde_json::json;
use type_safe_onepassword_sdk_unofficial::{
    FieldId, Item, ItemCategory, ItemField, ItemFieldType, ItemId, SecretString, VaultId,
};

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
    let output = CredentialOutput::from_item(&item).unwrap();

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

    let output = CredentialOutput::from_item(&item).unwrap();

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

    let output = CredentialOutput::from_item(&item).unwrap();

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
    let output = CredentialOutput::from_item(&item).unwrap();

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
        let error = CredentialOutput::from_item(&item)
            .err()
            .expect("expected invalid expiration");

        assert!(error.starts_with(expected), "{value:?}: {error}");
    }
}

#[test]
fn formats_unix_epoch_and_pre_epoch_timestamps() {
    assert_eq!(unix_str_to_rfc3339("0").unwrap(), "1970-01-01T00:00:00Z");
    assert_eq!(unix_str_to_rfc3339("-1").unwrap(), "1969-12-31T23:59:59Z");
}
