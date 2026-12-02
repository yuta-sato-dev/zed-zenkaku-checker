#!/usr/bin/env node
import {
  createConnection,
  DiagnosticSeverity,
  ProposedFeatures,
  TextDocuments,
  TextDocumentSyncKind,
  type Diagnostic,
  type InitializeParams,
  type InitializeResult,
} from "vscode-languageserver/node.js";
import { TextDocument } from "vscode-languageserver-textdocument";
import { detect } from "./detect.js";
import { DEFAULT_SETTINGS, parseSettings, type Settings, type Severity } from "./settings.js";

const connection = createConnection(ProposedFeatures.all);
const documents = new TextDocuments(TextDocument);

const SEVERITY_MAP: Record<Severity, DiagnosticSeverity> = {
  error: DiagnosticSeverity.Error,
  warning: DiagnosticSeverity.Warning,
  information: DiagnosticSeverity.Information,
  hint: DiagnosticSeverity.Hint,
};

let settings: Settings = DEFAULT_SETTINGS;
let supportsConfiguration = false;

connection.onInitialize((params: InitializeParams): InitializeResult => {
  // initializationOptions: settings.json の lsp.zenkaku-checker.initialization_options
  settings = parseSettings(params.initializationOptions);
  supportsConfiguration = params.capabilities.workspace?.configuration === true;
  return {
    capabilities: {
      textDocumentSync: TextDocumentSyncKind.Incremental,
    },
  };
});

/** lsp.zenkaku-checker.settings (workspace/configuration) を取得する。未対応クライアントでは何もしない。 */
async function refreshSettings(): Promise<void> {
  if (!supportsConfiguration) return;
  try {
    const result: unknown = await connection.workspace.getConfiguration("zenkaku-checker");
    // 設定が空なら initializationOptions 由来の値を維持する
    if (result !== null && typeof result === "object" && Object.keys(result).length > 0) {
      settings = parseSettings(result);
    }
  } catch {
    // クライアントが応答しない場合は現在の設定を使い続ける
  }
}

function validate(doc: TextDocument): void {
  const diagnostics: Diagnostic[] = detect(doc.getText(), { kinds: settings.kinds }).map((f) => ({
    severity: SEVERITY_MAP[settings.severity],
    range: {
      start: { line: f.line, character: f.character },
      end: { line: f.line, character: f.character + f.length },
    },
    message: f.message,
    source: "zenkaku-checker",
    code: f.kind,
  }));
  void connection.sendDiagnostics({ uri: doc.uri, diagnostics });
}

connection.onInitialized(() => {
  void refreshSettings().then(() => documents.all().forEach(validate));
});

connection.onDidChangeConfiguration(() => {
  void refreshSettings().then(() => documents.all().forEach(validate));
});

documents.onDidChangeContent((e) => validate(e.document));
documents.onDidClose((e) => {
  void connection.sendDiagnostics({ uri: e.document.uri, diagnostics: [] });
});

documents.listen(connection);
connection.listen();
