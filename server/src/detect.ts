export type Kind =
  | "ideographic-space"
  | "other-space"
  | "zero-width"
  | "fullwidth-ascii";

export const ALL_KINDS: readonly Kind[] = [
  "ideographic-space",
  "other-space",
  "zero-width",
  "fullwidth-ascii",
];

export interface Finding {
  /** 0 始まりの行番号 */
  line: number;
  /** 0 始まりの UTF-16 コードユニット単位の列 (LSP の Position と同じ) */
  character: number;
  /** UTF-16 コードユニット数 */
  length: number;
  kind: Kind;
  codePoint: number;
  message: string;
}

export interface DetectOptions {
  kinds?: readonly Kind[];
}

const KIND_LABEL: Record<Kind, string> = {
  "ideographic-space": "全角スペース",
  "other-space": "紛らわしい空白",
  "zero-width": "ゼロ幅文字",
  "fullwidth-ascii": "全角英数・記号",
};

function classify(cp: number): Kind | undefined {
  if (cp === 0x3000) return "ideographic-space";
  // NBSP, en/em 系スペース(U+2000-200A), 狭い NBSP, 数式用スペース
  if (cp === 0x00a0 || (cp >= 0x2000 && cp <= 0x200a) || cp === 0x202f || cp === 0x205f) {
    return "other-space";
  }
  // ゼロ幅スペース/ジョイナー, WORD JOINER, BOM
  if ((cp >= 0x200b && cp <= 0x200d) || cp === 0x2060 || cp === 0xfeff) {
    return "zero-width";
  }
  if (cp >= 0xff01 && cp <= 0xff5e) return "fullwidth-ascii";
  return undefined;
}

function hex(cp: number): string {
  return "U+" + cp.toString(16).toUpperCase().padStart(4, "0");
}

export function detect(text: string, options: DetectOptions = {}): Finding[] {
  const enabled = new Set<Kind>(options.kinds ?? ALL_KINDS);
  const findings: Finding[] = [];
  let line = 0;
  let lineStart = 0;

  // for...of はコードポイント単位。位置は UTF-16 インデックスで自前管理する。
  let index = 0;
  for (const ch of text) {
    const cp = ch.codePointAt(0) as number;
    if (ch === "\n") {
      line++;
      lineStart = index + 1;
    } else {
      const kind = classify(cp);
      if (kind !== undefined && enabled.has(kind)) {
        findings.push({
          line,
          character: index - lineStart,
          length: ch.length,
          kind,
          codePoint: cp,
          message: `${KIND_LABEL[kind]} (${hex(cp)})`,
        });
      }
    }
    index += ch.length;
  }
  return findings;
}
