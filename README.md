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

- `src/lib.rs` … Zed 拡張(Rust/WASM)。npm から言語サーバーを導入し、Zed 同梱の Node で起動します。
- `server/` … 検出を行う Node 製 LSP(`zenkaku-checker-server`)。

## 開発用インストール

1. Rust を rustup で導入する(`wasm32-wasip2` ターゲットは Zed が自動追加)。
2. `server/` を npm に公開する(拡張は `npm_install_package` で取得するため必須)。
   ```
   cd server && npm install && npm run build && npm publish
   ```
3. Zed で `zed: install dev extension` を実行し、このリポジトリを選ぶ。
4. 不具合時は `zed: open log` を確認する。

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
cd server && npm test
```

## ライセンス

MIT
