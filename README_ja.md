# aws-credential-provider-with-onepassword

[English](README.md)

1Password のアイテムに保存した AWS 認証情報を、AWS CLI や `credential_process` 対応の AWS SDK で使うためのツールです。ローカルの 1Password デスクトップアプリを通じてアイテムを読み取り、認証情報を JSON で呼び出し元に渡します。アクセスの認可はデスクトップアプリが行い、承認が必要な場合は確認画面が表示されます。 [AWS プロセス認証情報プロバイダー](https://docs.aws.amazon.com/sdkref/latest/guide/feature-process-credentials.html)

## 動作環境

- Apple Silicon 搭載の Mac（macOS arm64）。CI では Linux の x86-64・arm64（GNU）向けバイナリもビルドしますが、Linux 上での動作は未検証です。
- 対象のアイテムを読み取れるアカウントでサインインした 1Password デスクトップアプリ。このツールと呼び出し元は、デスクトップアプリと同じ OS ユーザーで実行してください。
- AWS CLI または `credential_process` 対応の AWS SDK。

1Password デスクトップアプリの **Settings → Developer → Integrate with the 1Password SDKs → Integrate with other apps** を有効にします。このツールは、デスクトップアプリとの連携に非公式の Rust SDK を使います。 [SDK の設定手順](https://docs.rs/crate/onepassword-sdk-unofficial/latest)

## インストール

### Homebrew（推奨）

```sh
brew install sinofseven/luciferous-tap/aws-credential-provider-with-onepassword
```

### GitHub Releases

リリースが公開されている場合は、[GitHub Releases](https://github.com/sinofseven/aws-credential-provider-with-onepassword/releases) から環境に合う ZIP をダウンロードし、実行ファイルを任意の場所に展開します。

### ソースからビルド

ソースからインストールする場合は、安定版の Rust と Cargo を用意し、リポジトリのルートで次を実行します。

```sh
cargo install --path . --locked
```

Cargo の既定のインストール先は `~/.cargo/bin/` です。

## 設定

### 1. 1Password アイテムを用意する

1Password でアイテムを作成または編集し、下表と同じラベルのフィールドを追加します。有効期限を含め、フィールドの型はテキストまたは値を隠す型（`Concealed`）を使います。

| 1Password のフィールドラベル | 値 | JSON キー |
| --- | --- | --- |
| `access_key_id` | AWS アクセスキー ID（必須） | `AccessKeyId` |
| `secret_access_key` | AWS シークレットアクセスキー（必須） | `SecretAccessKey` |
| `session_token` | 一時認証情報の AWS セッショントークン | `SessionToken` |
| `expiration` | 一時認証情報の有効期限。Unix タイムスタンプを秒単位の整数で入力すると、RFC 3339 形式に変換されます。 | `Expiration` |
| `account_id` | 認証情報に対応する AWS アカウント ID（任意） | `AccountId` |

長期アクセスキーを使う場合は `session_token` と `expiration` を省略します。一時認証情報を使う場合は両方を設定し、認証情報を更新するたびにアイテムの値も更新してください。ツールは実行のたびにアイテムを読み取り、`Version` が `1` の JSON を返します。 [AWS 認証情報の出力形式](https://docs.aws.amazon.com/sdkref/latest/guide/feature-process-credentials.html)

### 2. エイリアスを作成する

`account_id` には、1Password アカウントの UUID またはデスクトップアプリのサイドバーに表示されるアカウント名を指定します。非公式 Rust SDK では識別子として `my.1password.com` を使う例もあります。指定した識別子がサインイン済みのアカウントに一致するかは、デスクトップアプリが判定します。 [1Password デスクトップアプリ連携のリファレンス](https://pkg.go.dev/github.com/1password/onepassword-sdk-go@v0.5.0#WithDesktopAppIntegration)、[Rust SDK の使用例](https://docs.rs/crate/onepassword-sdk-unofficial/latest#example)

1Password CLI（`op`）を利用している場合は、`op vault list` で保管庫 ID、`op item list --vault VAULT_ID` でアイテム ID を確認できます。 [保管庫のコマンド](https://www.1password.dev/cli/reference/management-commands/vault)、[アイテムのコマンド](https://www.1password.dev/cli/reference/management-commands/item)

`~/.config/aws-credential-provider-with-onepassword/config.toml` を作成します。親ディレクトリが存在しない場合はあわせて作成してください。`aws-credential-provider-with-onepassword config path` で設定ファイルのパスを表示できます。

```toml
[[alias]]
name = "work"
account_id = "ONEPASSWORD_ACCOUNT_UUID"
vault_id = "VAULT_ID"
item_id = "ITEM_ID"
```

アカウント、保管庫、アイテムの値は実際の値に置き換えます。複数のアイテムを参照する場合は、アイテムごとに `[[alias]]` を追加します。

### 3. AWS プロファイルを設定する

`~/.aws/config` に以下のプロファイルを追加します。例では Apple Silicon Mac の Homebrew の既定パスを使っています。必要に応じて実行ファイルの実際の絶対パスに置き換え、利用する AWS リージョンを指定します。

```ini
[profile onepassword-work]
credential_process = /opt/homebrew/bin/aws-credential-provider-with-onepassword get --alias-name work
region = us-east-1
```

`credential_process` のパスには、`~` や環境変数を展開した値を記述します。パスに空白がある場合は、実行ファイルのパス全体を二重引用符で囲みます。 [AWS の実行ファイルのパス指定ルール](https://docs.aws.amazon.com/sdkref/latest/guide/feature-process-credentials.html)

次のコマンドを実行し、1Password から確認を求められたら承認します。コマンドは、使用した認証情報に対応する AWS の認証主体を表示します。

```sh
aws sts get-caller-identity --profile onepassword-work
```

表示されたアカウント ID と ARN が、意図した認証主体と一致することを確認します。 [AWS CLI コマンドリファレンス](https://docs.aws.amazon.com/cli/latest/reference/sts/get-caller-identity.html)

## ID を直接指定する

1Password のアカウント、保管庫、アイテムは引数でも指定できます。3 つすべてを指定すると、TOML 設定ファイルの読み込みは省略されます。エイリアスと個別の引数を併用する場合は、対応するエイリアスの値より引数が優先されます。

`get` は認証情報を平文で標準出力に書き出します。出力がログや共有中のターミナル画面に残らないように扱ってください。

```sh
aws-credential-provider-with-onepassword get \
  --account-id ONEPASSWORD_ACCOUNT_UUID \
  --vault-id VAULT_ID \
  --item-id ITEM_ID
```

## ライセンス

[MIT](LICENSE)
