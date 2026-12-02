import { test } from "node:test";
import assert from "node:assert/strict";
import { detect } from "../src/detect.js";

test("半角スペースは検出しない", () => {
  assert.deepEqual(detect("a b  c"), []);
});

test("全角スペース U+3000 を検出する", () => {
  const found = detect("a　b");
  assert.equal(found.length, 1);
  assert.deepEqual(
    { line: found[0]?.line, character: found[0]?.character, length: found[0]?.length },
    { line: 0, character: 1, length: 1 },
  );
  assert.equal(found[0]?.kind, "ideographic-space");
  assert.match(found[0]?.message ?? "", /U\+3000/);
});

test("NBSP を検出する", () => {
  const found = detect("a b");
  assert.equal(found[0]?.kind, "other-space");
  assert.match(found[0]?.message ?? "", /U\+00A0/);
});

test("ゼロ幅スペース U+200B と BOM U+FEFF を検出する", () => {
  const kinds = detect("a​b﻿c").map((f) => f.kind);
  assert.deepEqual(kinds, ["zero-width", "zero-width"]);
});

test("全角英数・記号を検出する", () => {
  const found = detect("Ａ１（）");
  assert.equal(found.length, 4);
  assert.ok(found.every((f) => f.kind === "fullwidth-ascii"));
  assert.match(found[0]?.message ?? "", /U\+FF21/);
});

test("日本語の通常文字(ひらがな・漢字・句読点)は検出しない", () => {
  assert.deepEqual(detect("こんにちは、世界。"), []);
});

test("複数行で line / character を正しく返す", () => {
  const found = detect("abc\nあ　い\n　");
  assert.deepEqual(
    found.map((f) => [f.line, f.character]),
    [
      [1, 1],
      [2, 0],
    ],
  );
});

test("CRLF でも行番号がずれない", () => {
  const found = detect("a\r\nb　");
  assert.deepEqual(
    found.map((f) => [f.line, f.character]),
    [[1, 1]],
  );
});

test("サロゲートペアの後でも UTF-16 オフセットで返す", () => {
  // 😀 は UTF-16 で 2 コードユニット
  const found = detect("😀　");
  assert.equal(found[0]?.character, 2);
});

test("kinds オプションで対象を絞れる", () => {
  const text = "　Ａ ";
  const only = detect(text, { kinds: ["ideographic-space"] });
  assert.deepEqual(
    only.map((f) => f.kind),
    ["ideographic-space"],
  );
});
