#!/usr/bin/env node
import {
  createConnection,
  DiagnosticSeverity,
  ProposedFeatures,
  TextDocuments,
  TextDocumentSyncKind,
  type Diagnostic,
  type InitializeResult,
} from "vscode-languageserver/node.js";
import { TextDocument } from "vscode-languageserver-textdocument";
import { detect } from "./detect.js";

const connection = createConnection(ProposedFeatures.all);
const documents = new TextDocuments(TextDocument);

connection.onInitialize((): InitializeResult => ({
  capabilities: {
    textDocumentSync: TextDocumentSyncKind.Incremental,
  },
}));

function validate(doc: TextDocument): void {
  const diagnostics: Diagnostic[] = detect(doc.getText()).map((f) => ({
    severity: DiagnosticSeverity.Warning,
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

documents.onDidChangeContent((e) => validate(e.document));
documents.onDidClose((e) => {
  void connection.sendDiagnostics({ uri: e.document.uri, diagnostics: [] });
});

documents.listen(connection);
connection.listen();
