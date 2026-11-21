use super::model::MAX_TEXT;
use serde_json::Value;
use std::path::Path;

/// Remplace le préfixe personnel par `~` et neutralise les jetons évidents.
pub fn redact_path(path: &Path, home: &Path) -> String {
    let text = path.display().to_string();
    if !home.as_os_str().is_empty() {
        if let Ok(rest) = path.strip_prefix(home) {
            if rest.as_os_str().is_empty() {
                return "~".to_string();
            }
            return format!("~/{}", rest.display());
        }
    }
    // Ne pas remplacer un préfixe textuel qui n'est pas un composant de chemin
    // (ex. /home/user-backup lorsque HOME vaut /home/user).
    redact_text(&text, Path::new(""))
}

/// Applique les règles de rédaction à un texte libre. Idempotent.
pub fn redact_text(input: &str, home: &Path) -> String {
    let mut out = input.to_string();

    let home_text = home.display().to_string();
    if home_text.len() > 1 && home_text != "/" {
        out = out.replace(&home_text, "~");
    }

    // Bloc PEM complet, en une fois.
    if out.contains("-----BEGIN") {
        out = "<redacted:clef-pem>".to_string();
    }

    out = redact_tokens(&out);

    if out.chars().count() > MAX_TEXT {
        out = out.chars().take(MAX_TEXT).collect::<String>() + "…";
    }
    out
}

fn redact_tokens(input: &str) -> String {
    let mut words = Vec::new();
    let mut redact_next = false;
    for word in input.split_whitespace() {
        if redact_next {
            words.push("<redacted>".to_string());
            redact_next = false;
            continue;
        }

        let lower = word.to_ascii_lowercase();
        let inline_bearer = lower
            .rfind("bearer:")
            .map(|index| (index, ':'))
            .or_else(|| lower.rfind("bearer=").map(|index| (index, '=')));
        if let Some((index, separator)) = inline_bearer {
            let value_start = index + "bearer".len() + 1;
            if value_start == word.len() {
                words.push(format!("{}Bearer{separator}", &word[..index]));
                redact_next = true;
            } else {
                words.push(format!("{}Bearer{separator}<redacted>", &word[..index]));
            }
            continue;
        }
        if lower.ends_with("bearer") {
            words.push(word.to_string());
            redact_next = true;
            continue;
        }
        let bare = word.trim_matches(|c: char| {
            matches!(
                c,
                '"' | '\'' | ',' | ';' | ':' | '(' | ')' | '[' | ']' | '{' | '}' | '.'
            )
        });
        if bare.eq_ignore_ascii_case("bearer") {
            words.push(word.to_string());
            redact_next = true;
        } else {
            words.push(redact_word(word));
        }
    }
    words.join(" ")
}

fn redact_word(word: &str) -> String {
    fn is_punct(c: char) -> bool {
        matches!(
            c,
            '"' | '\'' | ',' | ';' | ':' | '(' | ')' | '[' | ']' | '{' | '}' | '.'
        )
    }
    // Bornes calculées par caractère, pas par motif : `trim_start_matches(&str)`
    // retirerait aussi un préfixe présent au milieu du mot.
    let start = word.len() - word.trim_start_matches(is_punct).len();
    let end = word.trim_end_matches(is_punct).len();
    if start >= end {
        // Mot entièrement ponctuation : rien à rédiger, rien à paniquer.
        return word.to_string();
    }
    let trimmed = &word[start..end];
    let prefix = &word[..start];
    let suffix = &word[end..];

    const PREFIXES: [&str; 7] = [
        "sk-",
        "sk_",
        "ghp_",
        "github_pat_",
        "xoxb-",
        "xoxp-",
        "AKIA",
    ];
    if PREFIXES.iter().any(|p| {
        trimmed
            .get(..p.len())
            .is_some_and(|v| v.eq_ignore_ascii_case(p))
    }) && trimmed.len() >= 12
    {
        return format!("{prefix}<redacted>{suffix}");
    }
    if trimmed
        .get(..6)
        .is_some_and(|v| v.eq_ignore_ascii_case("bearer"))
    {
        return format!("{prefix}<redacted>{suffix}");
    }
    // En-tête JWT (`eyJ…`) : un jeton, même court.
    if trimmed.starts_with("eyJ") && trimmed.len() > 20 {
        return format!("{prefix}<redacted>{suffix}");
    }
    // Les clefs hex de 32 octets ou plus ne sont pas des identifiants publics.
    if trimmed.len() >= 64 && trimmed.chars().all(|c| c.is_ascii_hexdigit()) {
        return format!("{prefix}<redacted>{suffix}");
    }
    // Base64 long : une clef, pas un identifiant de diagnostic.
    if trimmed.len() >= 96
        && trimmed.chars().all(|c| {
            c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '=' || c == '-' || c == '_'
        })
    {
        return format!("{prefix}<redacted>{suffix}");
    }
    word.to_string()
}

pub(super) fn walk(
    value: &Value,
    path: &str,
    home: &str,
    node_id: Option<&str>,
    found: &mut Vec<String>,
) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                let child = format!("{path}.{k}");
                if is_secret_key(k) {
                    found.push(format!("{child} (clef interdite)"));
                }
                walk(v, &child, home, node_id, found);
            }
        }
        Value::Array(items) => {
            for (i, v) in items.iter().enumerate() {
                walk(v, &format!("{path}[{i}]"), home, node_id, found);
            }
        }
        Value::String(s) => {
            if let Some(issue) = inspect_string(path, s, home, node_id) {
                found.push(issue);
            }
        }
        _ => {}
    }
}

pub(super) fn is_secret_key(key: &str) -> bool {
    // Normalise aussi le camelCase (accessToken), les tirets et les espaces.
    let mut normalised = String::new();
    let mut previous_lower_or_digit = false;
    for ch in key.chars() {
        if ch.is_ascii_uppercase() && previous_lower_or_digit {
            normalised.push('_');
        }
        if ch.is_ascii_alphanumeric() {
            normalised.push(ch.to_ascii_lowercase());
            previous_lower_or_digit = ch.is_ascii_lowercase() || ch.is_ascii_digit();
        } else {
            normalised.push('_');
            previous_lower_or_digit = false;
        }
    }
    let compact = normalised.replace('_', "");
    [
        "secret",
        "private",
        "password",
        "passphrase",
        "token",
        "credential",
        "apikey",
        "mnemonic",
        "seed",
        "kemsk",
        "signsk",
        "privkey",
    ]
    .iter()
    .any(|needle| compact.contains(needle))
}

pub(super) fn inspect_string(
    path: &str,
    s: &str,
    home: &str,
    node_id: Option<&str>,
) -> Option<String> {
    if s.contains("-----BEGIN") {
        return Some(format!("{path} (bloc PEM)"));
    }
    let lower = s.to_ascii_lowercase();
    if let Some(index) = lower.find("bearer") {
        let after = s[index + "bearer".len()..]
            .trim_start_matches(|c: char| c.is_whitespace() || c == ':' || c == '=');
        if !after.is_empty() && !after.starts_with("<redacted>") {
            return Some(format!("{path} (jeton bearer)"));
        }
    }
    for marker in [
        "github_pat_",
        "ghp_",
        "xoxb-",
        "xoxp-",
        "sk-",
        "sk_",
        "akia",
    ] {
        if let Some(index) = lower.find(marker) {
            let candidate = &s[index..];
            let token_len = candidate
                .chars()
                .take_while(|c| {
                    !c.is_whitespace() && !matches!(c, ',' | ';' | ')' | ']' | '}' | '"' | '\'')
                })
                .count();
            if token_len >= marker.len() + 8 {
                return Some(format!("{path} (jeton fournisseur)"));
            }
        }
    }
    if !home.is_empty() && home.len() > 1 && s.contains(home) {
        return Some(format!("{path} (chemin personnel absolu)"));
    }
    let is_hex = s.len() >= 32 && s.chars().all(|c| c.is_ascii_hexdigit());
    if is_hex {
        if let Some(id) = node_id {
            if s == id {
                return None;
            }
        }
        if s.len() >= 64 {
            return Some(format!("{path} (hex de {} caractères)", s.len()));
        }
    }
    if s.len() >= 88 && looks_like_base64(s) {
        return Some(format!("{path} (base64 de {} caractères)", s.len()));
    }
    for word in s.split_whitespace() {
        let candidate = word.trim_matches(|c: char| {
            matches!(
                c,
                '"' | '\'' | ',' | ';' | ':' | '(' | ')' | '[' | ']' | '{' | '}' | '.'
            )
        });
        if candidate.starts_with("eyJ") && candidate.len() > 20 {
            return Some(format!("{path} (jeton JWT)"));
        }
    }
    None
}

fn looks_like_base64(s: &str) -> bool {
    s.len().is_multiple_of(4)
        && s.chars().all(|c| {
            c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '=' || c == '-' || c == '_'
        })
        && (s.contains('+') || s.contains('/') || s.ends_with('=') || s.contains('='))
}
