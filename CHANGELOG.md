# Changelog

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [v0.1.0] - 2026-12-15

### Added

- Retrieve AWS credentials from an item through the local 1Password desktop app and return version 1 `credential_process` JSON for the AWS CLI and compatible AWS SDKs.
- Support long-term and temporary credentials, including session tokens and conversion of Unix expiration timestamps to RFC 3339. Include the AWS account ID when present.
- Select a 1Password item by TOML alias or by explicit account, vault, and item IDs. Explicit IDs override alias values. Use `config path` to locate the TOML file.
- Package ZIP archives for Apple Silicon macOS and Linux x86-64 and arm64 (GNU) through GitHub Releases. Linux runtime behavior is unverified.
- Document Homebrew installation and AWS profile setup in English and Japanese. Request a Homebrew formula update when GitHub publishes a release marked as Latest.

[v0.1.0]: https://github.com/sinofseven/aws-credential-provider-with-onepassword/releases/tag/v0.1.0
