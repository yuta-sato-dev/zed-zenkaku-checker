# Zenkaku Checker (Zed extension)

Zed で全角スペース(U+3000)と半角スペースを見分けられない問題を、LSP の診断(波線)で解決します。

## 検出対象 (`kinds`)

| kind | 内容 |
| --- | --- |
| `ideographic-space` | 全角スペース U+3000 |
| `other-space` | NBSP (U+00A0)、U+2000–200A、U+202F、U+205F |
| `zero-width` | U+200B–200D、U+2060、BOM (U+FEFF) |
| `fullwidth-ascii` | 全角英数・記号 U+FF01–FF5E |

## 仕組み

- `src/lib.rs` … Zed 拡張(Rust/WASM)。GitHub Release から言語サーバーのバイナリを取得して起動します(PATH 上に `zenkaku-checker-server` があればそちらを優先)。
- `server/` … 検出を行う Rust 製 LSP(`zenkaku-checker-server`)。Node 等のランタイムは不要です。

## 開発用インストール

1. Rust を rustup で導入する(`wasm32-wasip2` ターゲットは Zed が自動追加)。
2. サーバーを手元でビルドして PATH に置く(リリース前の動作確認用):
   ```
   cargo install --path server
   ```
3. Zed で `zed: install dev extension` を実行し、このリポジトリを選ぶ。
4. 不具合時は `zed: open log` を確認する。

## リリース

`v0.1.0` のようなタグを push すると、GitHub Actions が 5 ターゲット
(Windows x64 / Linux x64・arm64 / macOS x64・arm64)のバイナリを
`zenkaku-checker-server-<target>.zip` として Release に添付します。
拡張は最新リリースからこの zip を取得します。

## 設定 (settings.json)

```json
{
  "lsp": {
    "zenkaku-checker": {
      "initialization_options": {
        "severity": "warning",
        "kinds": ["ideographic-space", "other-space", "zero-width", "fullwidth-ascii"]
      }
    }
  }
}
```

- `severity`: `error` / `warning`(既定) / `information` / `hint`
- `kinds`: 上表の種別。既定は全種別。

## 対応言語

`extension.toml` の `languages` に列挙した言語のみで動作します。足りない言語は追記してください。

## 開発

```
cargo test --manifest-path server/Cargo.toml
```

## ライセンス

MIT
