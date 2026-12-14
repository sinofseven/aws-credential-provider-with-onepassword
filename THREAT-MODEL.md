# Threat model: aws-credential-provider-with-onepassword
<!-- threat-model-format: 1 -->

## System

現行 CLI と予定している配布方針の所有者レビュー済み。参照したソースはコミット `f9df270`。個別環境に依存する条件は、その条件が結論を左右する場合に確認する。
Rust のローカル CLI で、`get` は引数と TOML から取得先を決め、1Password アイテムを AWS 向けの認証情報 JSON として標準出力に渡す。`config path` は設定パスを表示する。認証情報に関する CLI の責務は、1Password からの取得と呼び出し元への受け渡しに限る。AWS 認証主体の選択、認証情報の利用可否、受領後の管理は利用者・呼び出し元・AWS 側が担う。
正式サポートと動作検証の対象は Apple Silicon の macOS（`arm64`）。非公式 SDK を介し、1Password デスクトップアプリのネイティブライブラリと IPC を使用する。`Cargo.lock` の固定版 SDK には Linux の実装経路もある。Linux 向けは `amd64` と `arm64` の musl ビルドを GitHub Releases と Homebrew Tap の両方で配布する予定。Linux の動作検証は実施しない。
主用途は、AWS の共有設定で `credential_process` に指定する Process Credential Provider。1Password から認証情報を取得する過程に、デスクトップアプリ連携による利用者確認を組み込む。サポート対象は、端末利用者が自身の OS アカウントと 1Password デスクトップセッションで直接実行する形態、および同じ OS アカウントの AWS CLI / SDK が起動し標準出力を受け取る形態に限る。AWS 設定、CLI の設定、起動環境、1Password のインストール先は本人または端末管理者が管理する構成を前提とする。別の一般ユーザーが AWS プロファイル設定や CLI の `config.toml` を直接、または親ディレクトリの操作を通じて書き換えられる構成はサポート対象に含めない。実際の権限が結論を左右する場合は個別の端末設定を確認する。
テスト、IDE 設定、Git 管理外の `tmp/` 設計メモは CLI の実行経路に入らない。所有者の認識では CLI 本体は実装済みで、このリポジトリの配布の仕組みは未着手。ソースからのローカルビルドに加え、GitHub Actions でビルドした CLI を対象ごとの ZIP にまとめ、README とライセンス文書を同梱して GitHub Releases と Homebrew Tap で配布する予定。独自インストーラーやインストール用スクリプトは同梱しない。具体的なワークフロー設定は配布実装時に確認する。

## Principals

- P1 下位権限のローカル主体。Controls: 別の非管理者 OS アカウントのファイルやプロセス、または本人に提供するプロジェクトやツールの入力。後者は本人の起動入力に間接的に影響し得る範囲を想定する。どの引数・環境・入出力先に影響できるかは一律に仮定せず、実際の呼び出し経路で立証できる能力を評価に用いる。Trusted for: 対象利用者の認証情報へのアクセス権限なし。本人の OS アカウントでの任意コード実行能力はこの主体の前提に含めない。
- P2 1Password アイテム編集者。現時点で想定する編集者は CLI を利用する本人（P3）。Controls: 自身が編集できるアイテムのフィールド名・型・値・並び順。Trusted for: 自身が利用するアイテムの更新。本人が意図して AWS プロファイルの認証主体を切り替えることも許容する。
- P3 CLI を起動する利用者または呼び出し元プロセス。Controls: コマンド、ID、エイリアス、起動時の環境、出力の受け取り方。Trusted for: 本人に許可された取得先を設定と明示引数で選ぶこと、標準出力の受け取り、および受け取った後の保存・転送の管理。読み取りの認可は P4 が担う。
- P4 1Password デスクトップアプリと IPC ライブラリ。Controls: SDK の初期化・取得への応答、返却する復号済みアイテム。Trusted for: 利用者確認のタイミングとアイテム読み取りの認可。有効と判断した既存の承認による取得も許容する。接続先の認証と返却データの真正性の保証は SDK とデスクトップ連携に委ねる。CLI は独自の認証を行わない。
- P5 AWS 側の呼び出し元と権限制御。Controls: AWS CLI / SDK はプロファイルの読み込みと認証情報 JSON の消費を担い、AWS は認証情報の有効性と AWS リソースへのアクセス可否を判断する。Trusted for: 呼び出し元による認証情報の受領後の保存・転送の管理と、AWS 側の権限制御。共通の IAM ポリシーや保存・ログ設定は前提とせず、結論を左右する場合に個別の構成を確認する。
- P6 ビルド・配布の管理者と依存元。Controls: ソース、Cargo の依存解決入力、実行バイナリとデスクトップライブラリの導入経路。予定する配布経路では、リリースタグの作成・更新とドラフトの手動公開を担う所有者本人、対象の Tap リポジトリで更新処理を起動する GitHub App、配布定義を書き込む Tap 側のワークフローが関与する。Trusted for: 配布物と依存物の完全性の確保。成果物の照合には GitHub Releases のアセット情報の SHA-256 を用いる。App には、対象の Tap リポジトリで `workflow_dispatch` を行うための `Actions: write` を付与する方針で、実際の設定は配布実装時に確認する。

## Assets

- A1 AWS のアクセスキー ID、シークレットアクセスキー、一時認証情報のセッショントークン、および標準出力に含まれるその組。長期アクセスキーと一時認証情報の両方がサポート対象。開示の成立と、具体的に行使できる AWS 権限は区別し、後者は対象の利用構成と権限の証拠で評価する。
- A2 取得先の整合性。1Password のアカウント・保管庫・アイテム ID とエイリアス設定が、利用者が対象 AWS プロファイルに設定した取得先を指すこと。対応は利用者が設定する。
- A3 1Password のデスクトップ認可と復号済みアイテム。SDK からアプリに渡るアイテム全体には、出力に必要なフィールド以外のデータも含まれ得る。
- A4 AWS 側に渡す認証情報の整合性と取得の可用性。選択されたアイテムの値と `AccountId`・期限の対応を保ち、利用者が必要なときに認証情報を受け取れること。欠損・期限切れを含む認証情報の利用可否は AWS CLI / SDK や AWS 側に委ねる。
- A5 CLI 実行ファイル、ビルド依存関係、実行時のネイティブ IPC ライブラリの完全性。いずれも認証情報を扱う実行経路に関わる。
- A6 予定する配布経路の完全性。リリースタグ、ビルド成果物とその SHA-256、公開操作、Homebrew Tap の配布定義、リポジトリをまたぐ GitHub App の認証と更新権限。これらが利用者に届く実行ファイルの由来を決める。

## Wanted

- W1 本来の受け取り手以外が AWS 認証情報を受け取る。 Where: S1, S2, S3, S4. Why: A1 の漏えいにつながる。
- W2 下位権限の主体が引数・設定を通じて意図しない取得先への切り替えを起こすか、1Password の読み取り認可に反してアイテムを取得する。 Where: S1, S2. Why: A2 と A3 を保護する。
- W5 ビルド・配布・実行時の読み込みの境界で実行コードが差し替わり、認証情報を扱う経路に入る。配布経路は実装後に評価する。 Where: S2, S4. Why: A1、A3、A5、A6 を保護する。
- W3 第三者が本人の意図に反してアイテムの値や変換後の出力に影響し、意図しない AWS 認証主体や期限情報を呼び出し元に渡す。 Where: S2, S3. Why: A4 の整合性を保護する。
- W4 取得エラーや入力内容により、利用者が依存する認証情報の取得を下位権限の主体が妨げる。 Where: S1, S2, S3. Why: A4 の可用性を保護する。

## Not wanted

所有者が対応不要として登録した項目は現時点でない。

## Validation

- V1 入力を制御する主体、その権限、越える信頼境界、制御の実装箇所、影響を受ける主体・資産・具体的な結果を示す。ソースベースのレビューでは、必要な経路と結果をソースで立証できれば認定できる。結論を左右する外部条件が未確認の場合は、その条件と必要な証拠を記録して保留する。
- V2 設定と取得先の根拠は `tests/cli.rs` と `src/cli/get/tests.rs`。一時ホームの CLI テストと引数解決テストが、設定エラー、ID 不足、明示値優先を確認する構成になっている。
- V3 出力変換の根拠は `src/credentials/tests.rs`。合成した `Item` で JSON の項目、対象フィールドの選択、欠損、不正な期限の扱いを確認する構成になっている。
- V4 実際の 1Password の許可範囲と AWS 呼び出し元での出力の扱いは、まず固定版依存のソースと所有者が提示する設定で確認する。動作確認が必要で、選択した監査方式が実行を許す場合は、隔離環境で合成データを使う。

## Surfaces

### S1 CLI 引数・ローカル設定

- paths: `src/main.rs`, `src/cli.rs`, `src/cli/get.rs`, `src/cli/get/tests.rs`, `src/cli/config.rs`, `src/config.rs`, `tests/cli.rs`
- reached by: P3。P1 から引数・設定・起動環境に間接的な影響が届く経路を確認対象とする。
- input: 呼び出し元が AWS の共有設定の `credential_process` から渡すコマンドと引数、または直接起動の引数。実行ファイルの指定方法は呼び出し元に委ねる。AWS 共通リファレンスではフルパスとファイル名による `PATH` 検索が示され、個別 SDK の要件は呼び出し元に従う。`get` は `--account-id`、`--vault-id`、`--item-id`、`--alias-name` を受け取り、OS が解決するホーム（Unix では `HOME` の影響を受ける）の `~/.config/aws-credential-provider-with-onepassword/config.toml` の `[[alias]]` を読む。 [AWS 共通リファレンス](https://docs.aws.amazon.com/sdkref/latest/guide/feature-process-credentials.html)・[AWS SDK for Java 2.x](https://docs.aws.amazon.com/sdk-for-java/latest/developer-guide/credentials-process.html)
- invariants:
  - I1 `config path` の表示と `get` の読み込みは同じ設定パスの計算を使い、`config path` は設定を読み取らず SDK を初期化しない。 Enforced: `src/config.rs` `path`、`Config::load`、`src/cli/config.rs` `Command::run`。
  - I2 読み込みの `NotFound` は空の設定になる。その他の読み込みエラー、TOML の解析・型エラーは取得処理へ進む前に返る。 Enforced: `src/config.rs` `Config::load`、`src/cli/get.rs` `Args::run`。
  - I3 各 ID は明示引数を優先し、未指定の ID だけを最初の名前完全一致エイリアスから補う。いずれかが未解決なら SDK 呼び出しに進まない。 Enforced: `src/config.rs` `Config::alias`、`src/cli/get.rs` `Args::resolve_item_location`、`Args::run`。
- sinks: ホーム配下のパスの読み込みと TOML 解析、設定パスの標準出力、SDK に渡す取得先の決定、設定エラーの標準エラー出力。

### S2 SDK 初期化・1Password アイテム取得

- paths: `src/onepassword.rs`, `src/cli/get.rs`, `Cargo.toml`, `Cargo.lock`
- reached by: P3、P4。P1 から起動環境やライブラリ選択に間接的な影響が届く経路を確認対象とする。
- input: 解決済みのアカウント・保管庫・アイテム ID、OS とローカルの IPC ライブラリ、デスクトップアプリの応答。固定版 `onepassword-sdk-unofficial` 0.3.1 の `src/transport/unix.rs` の `candidate_library_paths` は macOS で `/Applications` と `HOME` 配下の `Applications` を候補にする。プロジェクト独自のインストール先の制限は設けず、実際の読み込み先と権限が結論を左右する場合に確認する。
- invariants:
  - I4 アカウント ID は SDK クライアント初期化に渡し、保管庫 ID とアイテム ID は対応する型で単一アイテム取得に渡す。統合名はビルド時のパッケージ名を使う。 Enforced: `src/onepassword.rs` `ItemLocation::fetch`。
  - I5 クライアント初期化または単一アイテム取得がエラーを返した場合、認証情報変換に進まない。 Enforced: `src/onepassword.rs` `ItemLocation::fetch`、`src/cli/get.rs` `Args::run`。
- sinks: プロセス内でのネイティブライブラリ読み込み、デスクトップアプリへの認可・読み取り要求、復号済みアイテムと SDK エラーの受領。利用者確認と読み取り認可は P4 に委ね、承認の有効期間・適用範囲についてプロジェクト独自の基準は設けない。実環境の承認設定や挙動は、結論を左右する場合に確認する。

### S3 アイテム変換・認証情報の受け渡し

- paths: `src/credentials.rs`, `src/credentials/tests.rs`, `src/cli/get.rs`, `src/main.rs`
- reached by: P2、P3、P4、P5。P1 から出力先に間接的な影響が届く経路を確認対象とする。
- input: SDK の `Item` 内のフィールドと、プロセスの標準出力・標準エラーを受け取る起動元。
- invariants:
  - I6 `Version` は数値の `1`。出力に採用するアイテム値は、`access_key_id`、`secret_access_key`、`session_token`、`expiration`、`account_id` ごとに、タイトルが完全一致し型が `Text` または `Concealed` の最初のフィールド。該当値のない出力項目は省略し、`AccountId` はアイテム値から得る。 Enforced: `src/credentials.rs` `CredentialOutput`、`CredentialOutput::from_item`、`get_field`。
  - I7 採用した期限は Unix 秒として解析し RFC 3339 に変換する。解析、日時への変換、整形のエラーは認証情報出力前に返る。 Enforced: `src/credentials.rs` `unix_str_to_rfc3339`、`CredentialOutput::from_item`、`src/cli/get.rs` `Args::run`。
  - I8 認証情報のプロパティ名は型で定義し、項目値は JSON シリアライザに渡す。JSON の生成に成功してから標準出力へ渡す。 Enforced: `src/credentials.rs` `CredentialOutput`、`src/cli/get.rs` `Args::run`。
- sinks: 認証情報を含む平文 JSON の標準出力、エラーメッセージの標準エラー出力、`credential_process` を使う AWS CLI / SDK による JSON の消費。CLI は取得した項目の形式変換と受け渡しを担い、認証主体、有効性、権限を判定しない。欠損・期限切れを含む認証情報の利用可否は AWS CLI / SDK や AWS 側に委ね、受領後の保存・ログ転送は呼び出し元が管理する。

### S4 ビルド・依存解決

- paths: `Cargo.toml`, `Cargo.lock`
- reached by: P6
- input: Cargo マニフェスト、ロックファイル、クレートレジストリとビルドツール。予定する配布経路では、所有者本人に限定してリリースタグを作成・更新する。タグのプッシュで GitHub Actions がリリースビルドを行い、GitHub Releases のドラフトを作成する。公開は所有者本人の手動操作に限る。その公開を契機に GitHub App 認証で Tap 側のワークフローを `workflow_dispatch` で起動する。Tap 側は公開リポジトリの GitHub Releases API から対象 ZIP アセットの URL と `digest` を取得し、ZIP 全体の SHA-256 を Formula に記録する。直接ダウンロード時も同じ公開アセット情報で ZIP を照合できる。このリポジトリの配布設定は未実装。 [GitHub のワークフロー API](https://docs.github.com/en/rest/actions/workflows?apiVersion=2026-03-10#create-a-workflow-dispatch-event)・[GitHub Release assets REST API](https://docs.github.com/en/rest/releases/assets?apiVersion=2022-11-28)・[Homebrew の配布物検証](https://docs.brew.sh/Homebrew-Security-and-Supply-Chain)
- invariants:
  - I9 アプリの直接依存はマニフェストで完全一致のバージョンを指定する。ロックファイルには解決済みバージョンとレジストリ取得物のチェックサムを記録する。 Enforced: `Cargo.toml` `[dependencies]`、`Cargo.lock` `[[package]]`。公式リリースのビルドでは、タグの `Cargo.lock` を使用し `--locked` を必須にする。リリースワークフローでの強制は未実装。 [Cargo 公式リファレンス](https://doc.rust-lang.org/cargo/commands/cargo-build.html)
- sinks: Clap・dirs・Serde・TOML・serde_json・time による入力解決と出力、および `type-safe-onepassword-sdk-unofficial` 0.3.1-rev.1 と間接依存 `onepassword-sdk-unofficial` 0.3.1 による外部接続を含む実行バイナリの生成。予定する配布経路では、成果物の公開、別リポジトリのワークフロー起動、Tap の配布定義への書き込み、利用者によるインストールも含む。Tap は OS と CPU に応じて macOS `arm64`、Linux `amd64` musl、Linux `arm64` musl のアセットを選ぶ。App の権限は対象の Tap リポジトリでの起動に必要な範囲に限定し、配布定義の書き込みは Tap 側のワークフローが担う。公開済みのタグとアセットは同一バージョンのまま差し替えず、修正は新しいバージョンとして公開する。

## Global invariants

- G1 `get` の認証情報出力には、設定読み込み、ID 解決、SDK 取得、型付き変換、JSON 生成の成功が必要である。各段階が返すエラーは出力前に伝播する。 Enforced: `src/cli/get.rs` `Args::run`、`src/main.rs` `main`。
- G2 アプリ自身の取得経路はアイテムの読み取りのみを呼び出し、変換した認証情報はメモリ上の JSON から標準出力へ渡す。 Enforced: `src/onepassword.rs` `ItemLocation::fetch`、`src/credentials.rs` `CredentialOutput::from_item`、`src/cli/get.rs` `Args::run`。
