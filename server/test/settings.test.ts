import { test } from "node:test";
import assert from "node:assert/strict";
import { DEFAULT_SETTINGS, parseSettings } from "../src/settings.js";

test("未指定・null・非オブジェクトは既定値", () => {
  assert.deepEqual(parseSettings(undefined), DEFAULT_SETTINGS);
  assert.deepEqual(parseSettings(null), DEFAULT_SETTINGS);
  assert.deepEqual(parseSettings("x"), DEFAULT_SETTINGS);
});

test("severity を指定できる", () => {
  assert.equal(parseSettings({ severity: "error" }).severity, "error");
  assert.equal(parseSettings({ severity: "hint" }).severity, "hint");
});

test("不正な severity は既定値", () => {
  assert.equal(parseSettings({ severity: "fatal" }).severity, "warning");
});

test("kinds で対象を絞れる", () => {
  assert.deepEqual(parseSettings({ kinds: ["ideographic-space"] }).kinds, ["ideographic-space"]);
});

test("kinds の未知の値は無視する", () => {
  assert.deepEqual(parseSettings({ kinds: ["ideographic-space", "bogus"] }).kinds, [
    "ideographic-space",
  ]);
});

test("kinds が配列でなければ既定値(全種別)", () => {
  assert.deepEqual(parseSettings({ kinds: "ideographic-space" }).kinds, DEFAULT_SETTINGS.kinds);
});
