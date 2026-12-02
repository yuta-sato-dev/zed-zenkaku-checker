mod detect;
mod settings;

use std::collections::HashMap;
use std::error::Error;

use lsp_server::{Connection, ErrorCode, Message, Notification, Response};
use lsp_types::{
    Diagnostic, DidChangeConfigurationParams, DidChangeTextDocumentParams,
    DidCloseTextDocumentParams, DidOpenTextDocumentParams, InitializeParams, NumberOrString,
    Position, PublishDiagnosticsParams, Range, ServerCapabilities, TextDocumentSyncCapability,
    TextDocumentSyncKind, Uri,
};
use serde_json::Value;

use crate::detect::detect;
use crate::settings::{parse_settings, Settings};

type AnyError = Box<dyn Error + Sync + Send>;

const SOURCE: &str = "zenkaku-checker";

fn publish(conn: &Connection, uri: &Uri, text: &str, settings: &Settings) -> Result<(), AnyError> {
    let diagnostics = detect(text, &settings.kinds)
        .into_iter()
        .map(|f| Diagnostic {
            range: Range::new(
                Position::new(f.line, f.character),
                Position::new(f.line, f.character + f.length),
            ),
            severity: Some(settings.severity),
            code: Some(NumberOrString::String(f.kind.id().to_string())),
            source: Some(SOURCE.to_string()),
            message: f.message,
            ..Default::default()
        })
        .collect();
    let params = PublishDiagnosticsParams {
        uri: uri.clone(),
        diagnostics,
        version: None,
    };
    conn.sender.send(Message::Notification(Notification::new(
        "textDocument/publishDiagnostics".to_string(),
        params,
    )))?;
    Ok(())
}

fn main() -> Result<(), AnyError> {
    let (conn, io_threads) = Connection::stdio();

    // 全文同期。差分適用が不要になり、文書の保持も単純になる。
    let capabilities = ServerCapabilities {
        text_document_sync: Some(TextDocumentSyncCapability::Kind(TextDocumentSyncKind::FULL)),
        ..Default::default()
    };
    let init_value = conn.initialize(serde_json::to_value(capabilities)?)?;
    let init: InitializeParams = serde_json::from_value(init_value)?;

    // settings.json の lsp.zenkaku-checker.initialization_options
    let mut settings = parse_settings(init.initialization_options.as_ref());
    let mut docs: HashMap<Uri, String> = HashMap::new();

    for msg in &conn.receiver {
        match msg {
            Message::Request(req) => {
                if conn.handle_shutdown(&req)? {
                    break;
                }
                conn.sender.send(Message::Response(Response::new_err(
                    req.id,
                    ErrorCode::MethodNotFound as i32,
                    format!("unsupported request: {}", req.method),
                )))?;
            }
            Message::Notification(n) => match n.method.as_str() {
                "textDocument/didOpen" => {
                    let p: DidOpenTextDocumentParams = serde_json::from_value(n.params)?;
                    let uri = p.text_document.uri;
                    publish(&conn, &uri, &p.text_document.text, &settings)?;
                    docs.insert(uri, p.text_document.text);
                }
                "textDocument/didChange" => {
                    let p: DidChangeTextDocumentParams = serde_json::from_value(n.params)?;
                    // FULL 同期なので、最後の変更が文書全体
                    if let Some(change) = p.content_changes.into_iter().last() {
                        let uri = p.text_document.uri;
                        publish(&conn, &uri, &change.text, &settings)?;
                        docs.insert(uri, change.text);
                    }
                }
                "textDocument/didClose" => {
                    let p: DidCloseTextDocumentParams = serde_json::from_value(n.params)?;
                    docs.remove(&p.text_document.uri);
                    publish(&conn, &p.text_document.uri, "", &settings)?;
                }
                "workspace/didChangeConfiguration" => {
                    let p: DidChangeConfigurationParams = serde_json::from_value(n.params)?;
                    // { "zenkaku-checker": {...} } 形式とフラット形式の両方を受け付ける
                    let raw: &Value = p.settings.get(SOURCE).unwrap_or(&p.settings);
                    settings = parse_settings(Some(raw));
                    for (uri, text) in &docs {
                        publish(&conn, uri, text, &settings)?;
                    }
                }
                _ => {}
            },
            Message::Response(_) => {}
        }
    }

    io_threads.join()?;
    Ok(())
}
