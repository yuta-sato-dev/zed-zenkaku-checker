use crate::detect::{Kind, ALL_KINDS};
use lsp_types::DiagnosticSeverity;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub severity: DiagnosticSeverity,
    pub kinds: Vec<Kind>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            severity: DiagnosticSeverity::WARNING,
            kinds: ALL_KINDS.to_vec(),
        }
    }
}

/// 外部入力 (settings.json 由来) を安全に Settings へ変換する。
/// 不正な値は黙って既定値にフォールバックする。
pub fn parse_settings(raw: Option<&Value>) -> Settings {
    let mut settings = Settings::default();
    let Some(obj) = raw.and_then(Value::as_object) else {
        return settings;
    };

    if let Some(s) = obj.get("severity").and_then(Value::as_str) {
        settings.severity = match s {
            "error" => DiagnosticSeverity::ERROR,
            "warning" => DiagnosticSeverity::WARNING,
            "information" => DiagnosticSeverity::INFORMATION,
            "hint" => DiagnosticSeverity::HINT,
            _ => settings.severity,
        };
    }

    if let Some(arr) = obj.get("kinds").and_then(Value::as_array) {
        let requested: Vec<&str> = arr.iter().filter_map(Value::as_str).collect();
        settings.kinds = ALL_KINDS
            .into_iter()
            .filter(|k| requested.contains(&k.id()))
            .collect();
    }

    settings
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn 未指定やnullや非オブジェクトは既定値() {
        assert_eq!(parse_settings(None), Settings::default());
        assert_eq!(parse_settings(Some(&Value::Null)), Settings::default());
        assert_eq!(parse_settings(Some(&json!("x"))), Settings::default());
    }

    #[test]
    fn severity_を指定できる() {
        assert_eq!(
            parse_settings(Some(&json!({"severity": "error"}))).severity,
            DiagnosticSeverity::ERROR
        );
        assert_eq!(
            parse_settings(Some(&json!({"severity": "hint"}))).severity,
            DiagnosticSeverity::HINT
        );
    }

    #[test]
    fn 不正な_severity_は既定値() {
        assert_eq!(
            parse_settings(Some(&json!({"severity": "fatal"}))).severity,
            DiagnosticSeverity::WARNING
        );
    }

    #[test]
    fn kinds_で対象を絞れる() {
        let s = parse_settings(Some(&json!({"kinds": ["ideographic-space"]})));
        assert_eq!(s.kinds, vec![Kind::IdeographicSpace]);
    }

    #[test]
    fn kinds_の未知の値は無視する() {
        let s = parse_settings(Some(&json!({"kinds": ["ideographic-space", "bogus"]})));
        assert_eq!(s.kinds, vec![Kind::IdeographicSpace]);
    }

    #[test]
    fn kinds_が配列でなければ全種別() {
        let s = parse_settings(Some(&json!({"kinds": "ideographic-space"})));
        assert_eq!(s.kinds, ALL_KINDS.to_vec());
    }
}
