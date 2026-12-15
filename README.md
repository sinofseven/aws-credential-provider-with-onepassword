# aws-credential-provider-with-onepassword

[日本語版](https://github.com/sinofseven/aws-credential-provider-with-onepassword/blob/master/README_ja.md)

Use AWS credentials stored in a 1Password item with the AWS CLI or an AWS SDK that supports `credential_process`. The provider reads the item through the local 1Password desktop app and returns credential JSON to the caller. The desktop app handles authorization and prompts you when approval is needed. [AWS process credential provider](https://docs.aws.amazon.com/sdkref/latest/guide/feature-process-credentials.html)

## Requirements

- Apple Silicon Mac (macOS arm64). CI also builds Linux binaries for x86-64 and arm64 (GNU), with Linux runtime behavior unverified.
- The 1Password desktop app, signed in to the account that can read the item. Run this provider and its caller under the same OS user as the desktop app.
- The AWS CLI or an SDK with support for `credential_process`.

In the 1Password desktop app, enable **Settings → Developer → Integrate with the 1Password SDKs → Integrate with other apps**. This provider uses an unofficial Rust SDK for desktop integration. [SDK setup](https://docs.rs/crate/onepassword-sdk-unofficial/latest)

## Install

### Homebrew (recommended)

```sh
brew install sinofseven/luciferous-tap/aws-credential-provider-with-onepassword
```

### GitHub Releases

When a release is available, download the ZIP for your platform from [GitHub Releases](https://github.com/sinofseven/aws-credential-provider-with-onepassword/releases) and extract the executable to a location of your choice.

### Build from source

To install from source with stable Rust and Cargo, run the following from the repository root.

```sh
cargo install --path . --locked
```

With Cargo's default installation directory, the executable is under `~/.cargo/bin/`.

## Configure

### 1. Prepare a 1Password item

Create or edit an item and add fields with the exact labels below. Use text or concealed fields for all values, including the expiration time.

| 1Password field label | Value | JSON key |
| --- | --- | --- |
| `access_key_id` | AWS access key ID, required | `AccessKeyId` |
| `secret_access_key` | AWS secret access key, required | `SecretAccessKey` |
| `session_token` | AWS session token for temporary credentials | `SessionToken` |
| `expiration` | Expiration of temporary credentials as an integer Unix timestamp in seconds. The provider converts it to RFC 3339. | `Expiration` |
| `account_id` | AWS account ID associated with the credentials, optional | `AccountId` |

For long-term credentials, leave out `session_token` and `expiration`. For temporary credentials, include both and update the item when the credentials rotate. Each invocation reads the stored values and returns JSON with `Version` set to `1`. [AWS credential output format](https://docs.aws.amazon.com/sdkref/latest/guide/feature-process-credentials.html)

### 2. Create an alias

For `account_id`, use your 1Password account UUID or the account name shown in the desktop app's sidebar. The unofficial Rust SDK also shows `my.1password.com` as an example identifier. The desktop app decides whether an identifier matches a signed-in account. [1Password desktop app integration reference](https://pkg.go.dev/github.com/1password/onepassword-sdk-go@v0.5.0#WithDesktopAppIntegration), [Rust SDK example](https://docs.rs/crate/onepassword-sdk-unofficial/latest#example)

If you use the separate 1Password CLI (`op`), `op vault list` shows vault IDs and `op item list --vault VAULT_ID` shows item IDs. [Vault commands](https://www.1password.dev/cli/reference/management-commands/vault), [item commands](https://www.1password.dev/cli/reference/management-commands/item)

Create `~/.config/aws-credential-provider-with-onepassword/config.toml` and its parent directory as needed. Run `aws-credential-provider-with-onepassword config path` to print the configuration file path.

```toml
[[alias]]
name = "work"
account_id = "ONEPASSWORD_ACCOUNT_UUID"
vault_id = "VAULT_ID"
item_id = "ITEM_ID"
```

Replace the example account, vault, and item values with your own. Add one `[[alias]]` block per item you want to reference.

### 3. Configure an AWS profile

Add this profile to `~/.aws/config`. The example uses the default Homebrew path on Apple Silicon. Replace it with the actual absolute path if needed and set the region for your workload.

```ini
[profile onepassword-work]
credential_process = /opt/homebrew/bin/aws-credential-provider-with-onepassword get --alias-name work
region = us-east-1
```

In `credential_process`, use the expanded path without `~` or environment variables. If the path contains spaces, wrap the full executable path in double quotes. [AWS executable path rules](https://docs.aws.amazon.com/sdkref/latest/guide/feature-process-credentials.html)

Run the following command and approve the request if 1Password prompts you. The command displays the AWS identity associated with the credentials.

```sh
aws sts get-caller-identity --profile onepassword-work
```

Check that the returned account and ARN match the identity you intended to use. [AWS CLI command reference](https://docs.aws.amazon.com/cli/latest/reference/sts/get-caller-identity.html)

## Use explicit IDs

You can pass the 1Password account, vault, and item directly. The provider skips the TOML file when all three flags are supplied. You can also combine an alias with individual flags. Each flag overrides the corresponding alias value.

`get` prints plaintext credentials to standard output. Keep that output out of logs and shared terminal sessions.

```sh
aws-credential-provider-with-onepassword get \
  --account-id ONEPASSWORD_ACCOUNT_UUID \
  --vault-id VAULT_ID \
  --item-id ITEM_ID
```

## License

[MIT](LICENSE)
