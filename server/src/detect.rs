#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    IdeographicSpace,
    OtherSpace,
    ZeroWidth,
    FullwidthAscii,
}

pub const ALL_KINDS: [Kind; 4] = [
    Kind::IdeographicSpace,
    Kind::OtherSpace,
    Kind::ZeroWidth,
    Kind::FullwidthAscii,
];

impl Kind {
    /// 設定 (`kinds`) と診断コードで使う識別子。
    pub fn id(self) -> &'static str {
        match self {
            Kind::IdeographicSpace => "ideographic-space",
            Kind::OtherSpace => "other-space",
            Kind::ZeroWidth => "zero-width",
            Kind::FullwidthAscii => "fullwidth-ascii",
        }
    }

    pub fn from_id(id: &str) -> Option<Kind> {
        ALL_KINDS.into_iter().find(|k| k.id() == id)
    }

    fn label(self) -> &'static str {
        match self {
            Kind::IdeographicSpace => "全角スペース",
            Kind::OtherSpace => "紛らわしい空白",
            Kind::ZeroWidth => "ゼロ幅文字",
            Kind::FullwidthAscii => "全角英数・記号",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// 0 始まりの行番号
    pub line: u32,
    /// 0 始まりの UTF-16 コードユニット単位の列 (LSP の Position と同じ)
    pub character: u32,
    /// UTF-16 コードユニット数
    pub length: u32,
    pub kind: Kind,
    pub message: String,
}

fn classify(c: char) -> Option<Kind> {
    match c as u32 {
        0x3000 => Some(Kind::IdeographicSpace),
        // NBSP, en/em 系スペース, 狭い NBSP, 数式用スペース
        0x00A0 | 0x2000..=0x200A | 0x202F | 0x205F => Some(Kind::OtherSpace),
        // ゼロ幅スペース/ジョイナー, WORD JOINER, BOM
        0x200B..=0x200D | 0x2060 | 0xFEFF => Some(Kind::ZeroWidth),
        0xFF01..=0xFF5E => Some(Kind::FullwidthAscii),
        _ => None,
    }
}

pub fn detect(text: &str, kinds: &[Kind]) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut line = 0u32;
    let mut column = 0u32; // 行頭からの UTF-16 オフセット

    for c in text.chars() {
        if c == '\n' {
            line += 1;
            column = 0;
            continue;
        }
        let width = c.len_utf16() as u32;
        if let Some(kind) = classify(c).filter(|k| kinds.contains(k)) {
            findings.push(Finding {
                line,
                character: column,
                length: width,
                kind,
                message: format!("{} (U+{:04X})", kind.label(), c as u32),
            });
        }
        column += width;
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(text: &str) -> Vec<Finding> {
        detect(text, &ALL_KINDS)
    }

    #[test]
    fn 半角スペースは検出しない() {
        assert!(all("a b  c").is_empty());
    }

    #[test]
    fn 全角スペースを検出する() {
        let f = all("a\u{3000}b");
        assert_eq!(f.len(), 1);
        assert_eq!((f[0].line, f[0].character, f[0].length), (0, 1, 1));
        assert_eq!(f[0].kind, Kind::IdeographicSpace);
        assert!(f[0].message.contains("U+3000"));
    }

    #[test]
    fn nbsp_を検出する() {
        let f = all("a\u{00A0}b");
        assert_eq!(f[0].kind, Kind::OtherSpace);
        assert!(f[0].message.contains("U+00A0"));
    }

    #[test]
    fn ゼロ幅文字と_bom_を検出する() {
        let kinds: Vec<Kind> = all("a\u{200B}b\u{FEFF}c").iter().map(|f| f.kind).collect();
        assert_eq!(kinds, vec![Kind::ZeroWidth, Kind::ZeroWidth]);
    }

    #[test]
    fn 全角英数記号を検出する() {
        let f = all("Ａ１（）");
        assert_eq!(f.len(), 4);
        assert!(f.iter().all(|x| x.kind == Kind::FullwidthAscii));
        assert!(f[0].message.contains("U+FF21"));
    }

    #[test]
    fn 日本語の通常文字は検出しない() {
        assert!(all("こんにちは、世界。").is_empty());
    }

    #[test]
    fn 複数行で行と列を正しく返す() {
        let pos: Vec<(u32, u32)> = all("abc\nあ\u{3000}い\n\u{3000}")
            .iter()
            .map(|f| (f.line, f.character))
            .collect();
        assert_eq!(pos, vec![(1, 1), (2, 0)]);
    }

    #[test]
    fn crlf_でも行番号がずれない() {
        let pos: Vec<(u32, u32)> = all("a\r\nb\u{3000}")
            .iter()
            .map(|f| (f.line, f.character))
            .collect();
        assert_eq!(pos, vec![(1, 1)]);
    }

    #[test]
    fn サロゲートペアの後でも_utf16_オフセットで返す() {
        // 😀 は UTF-16 で 2 コードユニット
        let f = all("😀\u{3000}");
        assert_eq!(f[0].character, 2);
    }

    #[test]
    fn kinds_で対象を絞れる() {
        let f = detect("\u{3000}Ａ\u{00A0}", &[Kind::IdeographicSpace]);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].kind, Kind::IdeographicSpace);
    }
}
