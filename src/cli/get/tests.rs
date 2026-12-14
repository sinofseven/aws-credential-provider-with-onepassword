use super::{Args, ItemLocation};
use crate::cli::{Cli, Command};
use crate::config::Config;
use clap::Parser;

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

fn parse_args(args: &[&str]) -> Args {
    let cli = Cli::try_parse_from(
        ["credential-provider", "get"]
            .into_iter()
            .chain(args.iter().copied()),
    )
    .unwrap();
    let Command::Get(args) = cli.command else {
        panic!("expected the get command");
    };
    args
}

fn resolve(args: &[&str]) -> Result<ItemLocation, String> {
    parse_args(args).resolve_item_location(|| Ok(toml::from_str::<Config>(CONFIG).unwrap()))
}

impl ItemLocation {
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
fn all_explicit_ids_skip_loading_config() {
    let args = [
        "--account-id",
        "cli-account",
        "--vault-id",
        "cli-vault",
        "--item-id",
        "cli-item",
    ];
    let load_config = || panic!("configuration should not be loaded when all IDs are explicit");
    let options = parse_args(&args)
        .resolve_item_location(load_config)
        .unwrap();
    assert_eq!(options.ids(), ("cli-account", "cli-vault", "cli-item"));

    let args = [args.as_slice(), &["--alias-name", "unknown"]].concat();
    let options = parse_args(&args)
        .resolve_item_location(load_config)
        .unwrap();
    assert_eq!(options.ids(), ("cli-account", "cli-vault", "cli-item"));
}

#[test]
fn unknown_alias_reports_only_missing_ids() {
    let error = resolve(&["--alias-name", "unknown", "--vault-id", "cli-vault"])
        .err()
        .expect("expected missing IDs");

    assert!(error.ends_with("(missing: account_id, item_id)"), "{error}");
}
