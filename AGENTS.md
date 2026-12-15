# Repository Guidelines

## プロジェクト構成

この CLI は Rust 2024 Edition を使用し、1Password デスクトップアプリから取得した AWS 認証情報を AWS の `credential_process` に渡します。`src/main.rs` は `src/cli.rs` の Clap CLI を呼び出します。サブコマンドは `src/cli/` にあります。`src/config.rs` は TOML 設定からエイリアスを読み込み、`src/onepassword.rs` はアイテムを取得し、`src/credentials.rs` はアイテムのフィールドを AWS 形式の認証情報 JSON に変換します。

CLI の使い方を変えた場合は、`README.md` と `README_ja.md` の両方を更新してください。`.github/workflows/` の GitHub Actions ワークフローは、配布用バイナリのビルドとパッケージ化、および Homebrew Formula の更新依頼を行います。

## ビルドと開発

- `cargo build --locked` で、リポジトリのロックファイルを使ってデバッグ用バイナリをビルドします。
- `cargo run --locked -- --help` でコマンド一覧を確認できます。`cargo run --locked -- config path` はローカルの設定ファイルのパスを表示します。
- `cargo test --locked` で単体テストと統合テストを実行します。
- `cargo fmt --check` で書式を確認し、`cargo fmt` で整形します。`cargo clippy --locked --all-targets` で CLI とテストを静的解析します。

## コーディング規約とテスト

rustfmt の既定設定に従い、インデントはスペース4つにします。モジュール名、関数名、テスト名には `snake_case`、型名には `PascalCase` を使ってください。`--alias-name` のような CLI オプション名は kebab-case にそろえ、JSON のフィールド名は AWS の仕様に従ってください。

テストには Rust 標準の `#[test]` を使います。単体テストは `src/cli/get/tests.rs` や `src/credentials/tests.rs` のように対象モジュールに対応するファイルに置き、`all_explicit_ids_skip_loading_config` のように検証する挙動が分かる名前を付けてください。CLI バイナリの統合テストは Unix 専用の `tests/cli.rs` に置き、既存の `TestHome` を使って設定を一時ディレクトリに分離してください。テストデータにはダミーの認証情報を使ってください。

## コミットとプルリクエスト

コミットの件名には変更内容を簡潔に書いてください。最近の手動コミットでは、`v0.1.0 の変更履歴を追加する` のような日本語の件名がよく使われています。プルリクエストには挙動の変更点と実行した確認項目を記載し、関連 Issue があればリンクしてください。

## 認証情報の取り扱い

`get` が成功したときは標準出力に AWS 認証情報の JSON だけを書き出し、診断メッセージは標準エラー出力に送ってください。実際の認証情報や非公開の 1Password ID は、テストデータ、ログ、プルリクエストの例に含めないでください。認証情報の処理やリリースワークフローを変更する際は、`THREAT-MODEL.md` を参照してください。
