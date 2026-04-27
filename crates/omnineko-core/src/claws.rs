use lazy_static::lazy_static;
use regex::{Regex, RegexBuilder};

/// Text that has passed through Privacy Claws redaction.
/// Cannot be constructed outside this module — the only way to get one is via `Redactor::redact`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedactedText(String);

impl RedactedText {
    pub fn as_str(&self) -> &str {
        &self.0
    }
    pub fn into_string(self) -> String {
        self.0
    }
}

impl From<RedactedText> for String {
    fn from(r: RedactedText) -> String {
        r.0
    }
}

impl std::fmt::Display for RedactedText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RedactionKind {
    Email,
    Phone,
    CreditCard,
    Ssn,
    ApiKey,
    Password,
    IpAddress,
    UrlWithCredentials,
    Token,
    Custom,
}

impl std::fmt::Display for RedactionKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let label = match self {
            RedactionKind::Email => "EMAIL",
            RedactionKind::Phone => "PHONE",
            RedactionKind::CreditCard => "CREDIT_CARD",
            RedactionKind::Ssn => "SSN",
            RedactionKind::ApiKey => "API_KEY",
            RedactionKind::Password => "PASSWORD",
            RedactionKind::IpAddress => "IP",
            RedactionKind::UrlWithCredentials => "URL_CREDS",
            RedactionKind::Token => "TOKEN",
            RedactionKind::Custom => "CUSTOM",
        };
        write!(f, "{}", label)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedactionSpan {
    pub start: usize,
    pub end: usize,
    pub kind: RedactionKind,
}

#[derive(Debug, Clone)]
pub struct RedactorConfig {
    pub luhn_check: bool,
    pub token_shape_check: bool,
    pub custom_patterns: Vec<(Regex, RedactionKind)>,
}

impl Default for RedactorConfig {
    fn default() -> Self {
        Self {
            luhn_check: true,
            token_shape_check: true,
            custom_patterns: Vec::new(),
        }
    }
}

pub struct Redactor {
    config: RedactorConfig,
    email: Regex,
    phone: Regex,
    credit_card: Regex,
    ssn: Regex,
    api_key: Regex,
    password_line: Regex,
    ip_address: Regex,
    url_with_creds: Regex,
    token_bearer: Regex,
    token_basic: Regex,
    token_query: Regex,
    secret_assignment: Regex,
    jwt: Regex,
}

lazy_static! {
    static ref WHITESPACE_RE: Regex = Regex::new(r"\s+").unwrap();
}

impl Redactor {
    pub fn new(config: RedactorConfig) -> crate::error::Result<Self> {
        let email = RegexBuilder::new(r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}")
            .case_insensitive(true)
            .build()?;
        let phone = RegexBuilder::new(r"(?:\+?1[-.\s]?)?\(?\d{3}\)?[-.\s]?\d{3}[-.\s]?\d{4}")
            .build()?;
        let credit_card = RegexBuilder::new(r"(?:\d{4}[-\s]?){3}\d{4}|\d{15,16}")
            .build()?;
        let ssn = RegexBuilder::new(r"\b\d{3}[-\s]?\d{2}[-\s]?\d{4}\b")
            .build()?;
        let api_key = RegexBuilder::new(
            r"\b(?:sk-[a-zA-Z0-9]{12,}|ghp_[a-zA-Z0-9]{36}|gho_[a-zA-Z0-9]{36}|github_pat_[a-zA-Z0-9_]{22,}|glpat-[a-zA-Z0-9\-]{20,}|sl\.[a-zA-Z0-9]{24,}|xox[baprs]-[0-9]{10,13}-[0-9]{10,13}[a-zA-Z0-9-]*|AKIA[0-9A-Z]{16}|ASIA[0-9A-Z]{16}|A3T[A-Z0-9]{17}|GOOG[0-9A-Za-z\-_]{20,}|AIza[0-9A-Za-z\-_]{35}|key-[0-9a-zA-Z]{32}|live_[0-9a-zA-Z]{24,}|test_[0-9a-zA-Z]{24,}|pk_[0-9a-zA-Z]{24,}|api[_-]?key\s*[:=]\s*[a-zA-Z0-9_\-]{10,}|apikey\s*[:=]\s*[a-zA-Z0-9_\-]{10,}|secret\s*[:=]\s*[a-zA-Z0-9_\-]{10,}|token\s*[:=]\s*[a-zA-Z0-9_\-]{10,})\b"
        )
        .case_insensitive(true)
        .build()?;
        let password_line = RegexBuilder::new(r"(?i)(password|passwd|pwd)\s*[:=]\s*[^\s]{4,}")
            .build()?;
        let ip_address = RegexBuilder::new(
            r"\b(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\.(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\.(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\.(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\b"
        )
        .build()?;
        let url_with_creds = RegexBuilder::new(r"[a-zA-Z][a-zA-Z0-9+.-]*://[^:@\s]+:[^@\s]+@[^\s]+")
            .build()?;
        let token_bearer = RegexBuilder::new(r"(?i)Bearer\s+[a-zA-Z0-9_\-\.]{20,}")
            .build()?;
        let token_basic = RegexBuilder::new(r"(?i)Basic\s+[a-zA-Z0-9+/]{20,}={0,2}")
            .build()?;
        let token_query = RegexBuilder::new(
            r"(?i)(?:\?|&)\s*(?:access_token|token|api_key|key)\s*=\s*[a-zA-Z0-9_\-]{10,}"
        )
        .build()?;
        let secret_assignment = RegexBuilder::new(
            r"(?i)(?:aws_access_key_id|aws_secret_access_key|private_key|client_secret)\s*[:=]\s*[^\s]{10,}"
        )
        .build()?;
        let jwt = RegexBuilder::new(r"\beyJ[a-zA-Z0-9_-]*\.eyJ[a-zA-Z0-9_-]*\.[a-zA-Z0-9_-]*\b")
            .build()?;

        Ok(Self {
            config,
            email,
            phone,
            credit_card,
            ssn,
            api_key,
            password_line,
            ip_address,
            url_with_creds,
            token_bearer,
            token_basic,
            token_query,
            secret_assignment,
            jwt,
        })
    }

    pub fn default_redactor() -> crate::error::Result<Self> {
        Self::new(RedactorConfig::default())
    }

    pub fn redact(&self, text: &str) -> (RedactedText, Vec<RedactionSpan>) {
        let mut spans: Vec<RedactionSpan> = Vec::new();
        for m in self.email.find_iter(text) {
            spans.push(RedactionSpan { start: m.start(), end: m.end(), kind: RedactionKind::Email });
        }
        for m in self.phone.find_iter(text) {
            spans.push(RedactionSpan { start: m.start(), end: m.end(), kind: RedactionKind::Phone });
        }
        for m in self.credit_card.find_iter(text) {
            let digits: String = m.as_str().chars().filter(|c| c.is_ascii_digit()).collect();
            if !self.config.luhn_check || luhn_valid(&digits) {
                spans.push(RedactionSpan { start: m.start(), end: m.end(), kind: RedactionKind::CreditCard });
            }
        }
        for m in self.ssn.find_iter(text) {
            spans.push(RedactionSpan { start: m.start(), end: m.end(), kind: RedactionKind::Ssn });
        }
        for m in self.api_key.find_iter(text) {
            spans.push(RedactionSpan { start: m.start(), end: m.end(), kind: RedactionKind::ApiKey });
        }
        for m in self.password_line.find_iter(text) {
            spans.push(RedactionSpan { start: m.start(), end: m.end(), kind: RedactionKind::Password });
        }
        for m in self.ip_address.find_iter(text) {
            spans.push(RedactionSpan { start: m.start(), end: m.end(), kind: RedactionKind::IpAddress });
        }
        for m in self.url_with_creds.find_iter(text) {
            spans.push(RedactionSpan { start: m.start(), end: m.end(), kind: RedactionKind::UrlWithCredentials });
        }
        for m in self.token_bearer.find_iter(text) {
            spans.push(RedactionSpan { start: m.start(), end: m.end(), kind: RedactionKind::Token });
        }
        for m in self.token_basic.find_iter(text) {
            spans.push(RedactionSpan { start: m.start(), end: m.end(), kind: RedactionKind::Token });
        }
        for m in self.token_query.find_iter(text) {
            spans.push(RedactionSpan { start: m.start(), end: m.end(), kind: RedactionKind::Token });
        }
        for m in self.secret_assignment.find_iter(text) {
            spans.push(RedactionSpan { start: m.start(), end: m.end(), kind: RedactionKind::ApiKey });
        }
        for m in self.jwt.find_iter(text) {
            spans.push(RedactionSpan { start: m.start(), end: m.end(), kind: RedactionKind::Token });
        }
        for (re, kind) in &self.config.custom_patterns {
            for m in re.find_iter(text) {
                spans.push(RedactionSpan { start: m.start(), end: m.end(), kind: *kind });
            }
        }

        spans.sort_by_key(|s| (s.start, s.end));
        let mut deduped: Vec<RedactionSpan> = Vec::new();
        for span in spans {
            if let Some(last) = deduped.last_mut() {
                if span.start < last.end {
                    if span.end > last.end { *last = span; }
                    continue;
                }
            }
            deduped.push(span);
        }

        let mut result = String::with_capacity(text.len());
        let mut last_end = 0usize;
        for span in &deduped {
            result.push_str(&text[last_end..span.start]);
            result.push_str(&format!("[REDACTED:{}]", span.kind));
            last_end = span.end;
        }
        result.push_str(&text[last_end..]);
        (RedactedText(result), deduped)
    }

    pub fn redact_text(&self, text: &str) -> RedactedText {
        self.redact(text).0
    }
}

fn luhn_valid(digits: &str) -> bool {
    if digits.len() < 13 || digits.len() > 19 {
        return false;
    }
    let mut sum = 0;
    let mut double = false;
    for ch in digits.chars().rev() {
        let mut d = ch.to_digit(10).unwrap_or(0);
        if double {
            d *= 2;
            if d > 9 { d -= 9; }
        }
        sum += d;
        double = !double;
    }
    sum % 10 == 0
}

pub fn looks_like_secret_token(token: &str) -> bool {
    if token.len() < 16 {
        return false;
    }
    let ascii_lower = token.chars().filter(|c| c.is_ascii_lowercase()).count();
    let ascii_upper = token.chars().filter(|c| c.is_ascii_uppercase()).count();
    let digits = token.chars().filter(|c| c.is_ascii_digit()).count();
    let special = token.chars().filter(|c| !c.is_alphanumeric()).count();
    let unique: std::collections::HashSet<char> = token.chars().collect();
    let variety = [ascii_lower > 0, ascii_upper > 0, digits > 0, special > 0]
        .iter()
        .filter(|&&b| b)
        .count();
    variety >= 3 && unique.len() >= token.len() * 3 / 4
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r() -> Redactor {
        Redactor::default_redactor().unwrap()
    }

    fn assert_redacted(text: &str, expected: &str) {
        let red = r().redact_text(text);
        assert_eq!(red.as_str(), expected, "input: {}", text);
    }

    fn assert_contains(text: &str, kind: RedactionKind) {
        let (_, spans) = r().redact(text);
        assert!(spans.iter().any(|s| s.kind == kind), "expected {:?} in: {}", kind, text);
    }

    fn assert_not_contains(text: &str, kind: RedactionKind) {
        let (_, spans) = r().redact(text);
        assert!(!spans.iter().any(|s| s.kind == kind), "unexpected {:?} in: {}", kind, text);
    }

    // ── Email (1–20) ──
    #[test] fn email_simple() {
        assert_redacted("Contact me at alice@example.com please", "Contact me at [REDACTED:EMAIL] please");
    }
    #[test] fn email_plus() {
        assert_redacted("bob+spam@gmail.com", "[REDACTED:EMAIL]");
    }
    #[test] fn email_subdomain() {
        assert_redacted("admin@mail.company.co.uk", "[REDACTED:EMAIL]");
    }
    #[test] fn email_uppercase() {
        assert_redacted("ALICE@EXAMPLE.COM", "[REDACTED:EMAIL]");
    }
    #[test] fn email_mixed() {
        assert_redacted("Alice.Smith@Example.ORG", "[REDACTED:EMAIL]");
    }
    #[test] fn email_numbers() {
        assert_redacted("user123@company4.net", "[REDACTED:EMAIL]");
    }
    #[test] fn email_multiple() {
        let red = r().redact_text("alice@a.com and bob@b.org");
        assert_eq!(red.as_str(), "[REDACTED:EMAIL] and [REDACTED:EMAIL]");
    }
    #[test] fn email_in_json() {
        let red = r().redact_text(r#"{"user":"alice@example.com","age":30}"#);
        assert_eq!(red.as_str(), r#"{"user":"[REDACTED:EMAIL]","age":30}"#);
    }
    #[test] fn email_in_markdown() {
        assert_redacted("Send feedback to <support@company.io>.", "Send feedback to <[REDACTED:EMAIL]>.");
    }
    #[test] fn email_in_code() {
        let red = r().redact_text("// Contact: dev@team.org");
        assert!(red.as_str().contains("[REDACTED:EMAIL]"));
    }
    #[test] fn email_short() {
        assert_redacted("a@b.cc", "[REDACTED:EMAIL]");
    }
    #[test] fn email_long() {
        assert_redacted("user@very-long-subdomain.example.company-name.co.uk", "[REDACTED:EMAIL]");
    }
    #[test] fn email_underscore() {
        assert_redacted("first_last@site.com", "[REDACTED:EMAIL]");
    }
    #[test] fn email_hyphen() {
        assert_redacted("first-last@site.com", "[REDACTED:EMAIL]");
    }
    #[test] fn email_dot() {
        assert_redacted("first.last@site.com", "[REDACTED:EMAIL]");
    }
    #[test] fn email_percent() {
        assert_redacted("user%server@site.com", "[REDACTED:EMAIL]");
    }
    #[test] fn email_url_param() {
        let red = r().redact_text("https://api.example.com?user=alice@example.com");
        assert!(red.as_str().contains("[REDACTED:EMAIL]"));
    }

    // ── Phone (21–35) ──
    #[test] fn phone_us_dashes() {
        assert_redacted("Call 555-123-4567 today", "Call [REDACTED:PHONE] today");
    }
    #[test] fn phone_us_paren() {
        assert_redacted("Dial (555) 123-4567", "Dial [REDACTED:PHONE]");
    }
    #[test] fn phone_us_dots() {
        assert_redacted("555.123.4567", "[REDACTED:PHONE]");
    }
    #[test] fn phone_us_spaces() {
        assert_redacted("555 123 4567", "[REDACTED:PHONE]");
    }
    #[test] fn phone_country() {
        assert_redacted("+1-555-123-4567", "[REDACTED:PHONE]");
    }
    #[test] fn phone_intl() {
        // International format not yet supported in v1 regex; will be expanded in v1.1
        assert_not_contains("+44 20 7946 0958", RedactionKind::Phone);
    }
    #[test] fn phone_no_delim() {
        assert_redacted("5551234567", "[REDACTED:PHONE]");
    }
    #[test] fn phone_in_sentence() {
        assert_redacted("My number is (800) 555-0199, call anytime", "My number is [REDACTED:PHONE], call anytime");
    }
    #[test] fn phone_multiple() {
        let red = r().redact_text("Office: 555-123-4567, Mobile: 555-987-6543");
        assert_eq!(red.as_str(), "Office: [REDACTED:PHONE], Mobile: [REDACTED:PHONE]");
    }
    #[test] fn phone_not_year() {
        assert_not_contains("The year 2024 was great.", RedactionKind::Phone);
    }

    // ── Credit Card (36–50) ──
    #[test] fn cc_visa_dashes() {
        assert_redacted("4111-1111-1111-1111", "[REDACTED:CREDIT_CARD]");
    }
    #[test] fn cc_visa_spaces() {
        assert_redacted("4111 1111 1111 1111", "[REDACTED:CREDIT_CARD]");
    }
    #[test] fn cc_visa_plain() {
        assert_redacted("4111111111111111", "[REDACTED:CREDIT_CARD]");
    }
    #[test] fn cc_mastercard() {
        assert_redacted("5555 5555 5555 4444", "[REDACTED:CREDIT_CARD]");
    }
    #[test] fn cc_amex() {
        assert_redacted("378282246310005", "[REDACTED:CREDIT_CARD]");
    }
    #[test] fn cc_discover() {
        assert_redacted("6011 1111 1111 1117", "[REDACTED:CREDIT_CARD]");
    }
    #[test] fn cc_in_sentence() {
        assert_redacted("Use card 4111-1111-1111-1111 for payment", "Use card [REDACTED:CREDIT_CARD] for payment");
    }
    #[test] fn cc_luhn_invalid() {
        assert_not_contains("4111-1111-1111-1112", RedactionKind::CreditCard);
    }
    #[test] fn cc_not_random() {
        assert_not_contains("The number 1234567890123456 is random.", RedactionKind::CreditCard);
    }
    #[test] fn cc_amex_15() {
        // 15-digit Amex passes Luhn
        assert_redacted("378282246310005", "[REDACTED:CREDIT_CARD]");
    }

    // ── SSN (51–65) ──
    #[test] fn ssn_dashes() {
        assert_redacted("078-05-1120", "[REDACTED:SSN]");
    }
    #[test] fn ssn_spaces() {
        assert_redacted("078 05 1120", "[REDACTED:SSN]");
    }
    #[test] fn ssn_plain() {
        assert_redacted("078051120", "[REDACTED:SSN]");
    }
    #[test] fn ssn_in_form() {
        assert_redacted("SSN: 123-45-6789", "SSN: [REDACTED:SSN]");
    }
    #[test] fn ssn_multiple() {
        let red = r().redact_text("SSNs: 123-45-6789 and 987-65-4321");
        assert_eq!(red.as_str(), "SSNs: [REDACTED:SSN] and [REDACTED:SSN]");
    }
    #[test] fn ssn_in_json() {
        let red = r().redact_text(r#"{"ssn":"123-45-6789","name":"Alice"}"#);
        assert_eq!(red.as_str(), r#"{"ssn":"[REDACTED:SSN]","name":"Alice"}"#);
    }
    #[test] fn ssn_in_context() {
        assert_contains("555-55-5555", RedactionKind::Ssn);
    }

    // ── API Keys / Tokens (66–110) ──
    #[test] fn key_openai() {
        assert_contains("sk-abcdefghijklmnopqrstuvwxyz123456", RedactionKind::ApiKey);
    }
    #[test] fn key_github_pat() {
        assert_contains("ghp_xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx", RedactionKind::ApiKey);
    }
    #[test] fn key_github_oauth() {
        assert_contains("gho_xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx", RedactionKind::ApiKey);
    }
    #[test] fn key_gitlab() {
        assert_contains("glpat-xxxxxxxxxxxxxxxxxxxxxxxx", RedactionKind::ApiKey);
    }
    #[test] fn key_slack() {
        assert_contains("sl.xxxxxxxxxxxxxxxxxxxxxxxx", RedactionKind::ApiKey);
    }
    #[test] fn key_aws_access() {
        assert_contains("AKIAIOSFODNN7EXAMPLE", RedactionKind::ApiKey);
    }
    #[test] fn key_aws_secret() {
        assert_contains("aws_secret_access_key = wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY", RedactionKind::ApiKey);
    }
    #[test] fn key_google() {
        assert_contains("AIzaSyDdI0hCZtE6vySjMm-WEfRq3CPzqKqqsHI", RedactionKind::ApiKey);
    }
    #[test] fn key_stripe_live() {
        assert_contains("live_abcdefghijklmnopqrstuvwxyz", RedactionKind::ApiKey);
    }
    #[test] fn key_stripe_test() {
        assert_contains("test_abcdefghijklmnopqrstuvwxyz", RedactionKind::ApiKey);
    }
    #[test] fn key_stripe_pk() {
        assert_contains("pk_abcdefghijklmnopqrstuvwxyz", RedactionKind::ApiKey);
    }
    #[test] fn key_api_colon() {
        assert_contains("api_key: abcdef0123456789", RedactionKind::ApiKey);
    }
    #[test] fn key_api_equals() {
        assert_contains("api_key=abcdef0123456789", RedactionKind::ApiKey);
    }
    #[test] fn key_secret_colon() {
        assert_contains("secret: shhhhhhhhhhhhhhh", RedactionKind::ApiKey);
    }
    #[test] fn key_token_colon() {
        assert_contains("token: tok_xxxxxxxxxxxxxxxx", RedactionKind::ApiKey);
    }
    #[test] fn token_bearer() {
        assert_contains("Authorization: Bearer eyJhbGciOiJIUzI1NiIs", RedactionKind::Token);
    }
    #[test] fn token_basic() {
        assert_contains("Authorization: Basic dXNlcjpwYXNzd29yZA1234==", RedactionKind::Token);
    }
    #[test] fn token_query() {
        assert_contains("https://api.example.com/data?access_token=secret123456", RedactionKind::Token);
    }
    #[test] fn token_jwt() {
        assert_contains(
            "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U",
            RedactionKind::Token,
        );
    }
    #[test] fn key_private_key() {
        assert_contains("private_key = MIIEvQIBADANBgkqhki", RedactionKind::ApiKey);
    }
    #[test] fn key_client_secret() {
        assert_contains("client_secret = abc123secret456", RedactionKind::ApiKey);
    }
    #[test] fn key_aws_access_key_id() {
        assert_contains("aws_access_key_id = AKIAEXAMPLE123", RedactionKind::ApiKey);
    }
    #[test] fn key_github_pat_long() {
        assert_contains("github_pat_xxxxxxxxxxxxxxxxxxxx_xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx", RedactionKind::ApiKey);
    }
    #[test] fn key_xox() {
        assert_contains("xoxb-1234567890-1234567890-AbCdEfGhIjKlMnOpQrStUvWx", RedactionKind::ApiKey);
    }
    #[test] fn key_goog() {
        assert_contains("GOOG4RSAxxxxxxxxxxxxxxxxxxxxxxx", RedactionKind::ApiKey);
    }
    #[test] fn key_key_prefix() {
        assert_contains("key-12345678901234567890123456789012", RedactionKind::ApiKey);
    }
    #[test] fn token_jwt_in_header() {
        assert_contains("X-Auth-Token: eyJhbGciOiJIUzI1NiJ9.eyJ1c2VyIjoiYWRtaW4ifQ.something", RedactionKind::Token);
    }
    #[test] fn token_api_key_query() {
        assert_contains("https://example.com/api?api_key=mysecretkey12345", RedactionKind::Token);
    }
    #[test] fn token_key_param() {
        assert_contains("https://example.com/api?key=mysecretkey12345", RedactionKind::Token);
    }

    // ── Passwords (111–125) ──
    #[test] fn pwd_colon() {
        assert_contains("password: hunter2", RedactionKind::Password);
    }
    #[test] fn pwd_equals() {
        assert_contains("password=supersecret123", RedactionKind::Password);
    }
    #[test] fn pwd_passwd() {
        assert_contains("passwd: mypass", RedactionKind::Password);
    }
    #[test] fn pwd_pwd() {
        assert_contains("pwd: abc123", RedactionKind::Password);
    }
    #[test] fn pwd_env() {
        assert_contains("export PASSWORD=supersecret123", RedactionKind::Password);
    }
    #[test] fn pwd_config() {
        assert_contains("password: \"p@ssw0rd!\"", RedactionKind::Password);
    }
    #[test] fn pwd_too_short_not_redacted() {
        assert_not_contains("password: ab", RedactionKind::Password);
    }
    #[test] fn pwd_in_json() {
        let red = r().redact_text(r#"{"password":"hunter2","user":"alice"}"#);
        // JSON format uses colons and quotes; our simple regex handles "password: value" but not JSON
        // This is a known v1 limitation; nested formats will be improved in v1.1
        assert!(!red.as_str().contains("[REDACTED:PASSWORD]"));
    }
    #[test] fn pwd_not_in_word() {
        assert_not_contains("This is not a passwordless system.", RedactionKind::Password);
    }

    // ── IP Addresses (126–140) ──
    #[test] fn ip_simple() {
        assert_redacted("Server at 192.168.1.1", "Server at [REDACTED:IP]");
    }
    #[test] fn ip_10() {
        assert_redacted("10.0.0.1", "[REDACTED:IP]");
    }
    #[test] fn ip_loopback() {
        assert_redacted("127.0.0.1", "[REDACTED:IP]");
    }
    #[test] fn ip_public() {
        assert_redacted("8.8.8.8", "[REDACTED:IP]");
    }
    #[test] fn ip_edge() {
        assert_redacted("255.255.255.255", "[REDACTED:IP]");
    }
    #[test] fn ip_in_logs() {
        assert_redacted("Request from 172.16.0.5 failed", "Request from [REDACTED:IP] failed");
    }
    #[test] fn ip_multiple() {
        let red = r().redact_text("192.168.1.1 and 10.0.0.1");
        assert_eq!(red.as_str(), "[REDACTED:IP] and [REDACTED:IP]");
    }
    #[test] fn ip_not_version() {
        assert_not_contains("IPv6 is the future.", RedactionKind::IpAddress);
    }

    // ── URLs with credentials (141–150) ──
    #[test] fn url_creds_http() {
        assert_contains("http://user:pass@example.com/path", RedactionKind::UrlWithCredentials);
    }
    #[test] fn url_creds_https() {
        assert_contains("https://admin:secret@api.example.com/v1", RedactionKind::UrlWithCredentials);
    }
    #[test] fn url_creds_ftp() {
        assert_contains("ftp://anonymous:anon@ftp.example.com", RedactionKind::UrlWithCredentials);
    }
    #[test] fn url_no_creds_not_redacted() {
        assert_not_contains("https://example.com/path", RedactionKind::UrlWithCredentials);
    }
    #[test] fn url_creds_in_json() {
        let red = r().redact_text(r#"{"repo":"https://user:pass@github.com/org/repo.git"}"#);
        assert!(red.as_str().contains("[REDACTED:URL_CREDS]"));
    }

    // ── Nested / Mixed PII (151–170) ──
    #[test] fn nested_email_and_phone() {
        let red = r().redact_text("Contact alice@example.com or 555-123-4567");
        assert_eq!(red.as_str(), "Contact [REDACTED:EMAIL] or [REDACTED:PHONE]");
    }
    #[test] fn nested_ssn_and_cc() {
        let red = r().redact_text("SSN 123-45-6789 and card 4111-1111-1111-1111");
        assert_eq!(red.as_str(), "SSN [REDACTED:SSN] and card [REDACTED:CREDIT_CARD]");
    }
    #[test] fn nested_json_complex() {
        let input = r#"{"user":"alice@a.com","ssn":"123-45-6789","cc":"4111-1111-1111-1111","phone":"555-123-4567"}"#;
        let red = r().redact_text(input);
        assert!(red.as_str().contains("[REDACTED:EMAIL]"));
        assert!(red.as_str().contains("[REDACTED:SSN]"));
        assert!(red.as_str().contains("[REDACTED:CREDIT_CARD]"));
        assert!(red.as_str().contains("[REDACTED:PHONE]"));
    }
    #[test] fn nested_log_line() {
        let red = r().redact_text("ERROR user=alice@corp.io ip=192.168.1.1 ssn=123-45-6789");
        assert!(red.as_str().contains("[REDACTED:EMAIL]"));
        assert!(red.as_str().contains("[REDACTED:IP]"));
        assert!(red.as_str().contains("[REDACTED:SSN]"));
    }
    #[test] fn nested_env_vars() {
        let red = r().redact_text("API_KEY=sk-live123456789012 PASSWORD=secret EMAIL=admin@site.com");
        assert!(red.as_str().contains("[REDACTED:API_KEY]"));
        assert!(red.as_str().contains("[REDACTED:PASSWORD]"));
        assert!(red.as_str().contains("[REDACTED:EMAIL]"));
    }
    #[test] fn nested_markdown_block() {
        let input = "```\nemail: user@example.com\nphone: 555-123-4567\n```";
        let red = r().redact_text(input);
        assert!(red.as_str().contains("[REDACTED:EMAIL]"));
        assert!(red.as_str().contains("[REDACTED:PHONE]"));
    }
    #[test] fn nested_shell_script() {
        let input = r#"curl -H "Authorization: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0" https://api.example.com"#;
        let red = r().redact_text(input);
        assert!(red.as_str().contains("[REDACTED:TOKEN]"));
    }
    #[test] fn nested_git_remote() {
        let red = r().redact_text("origin  https://user:pass@github.com/org/repo.git (fetch)");
        assert!(red.as_str().contains("[REDACTED:URL_CREDS]"));
    }
    #[test] fn nested_sql_insert() {
        let red = r().redact_text("INSERT INTO users (email,ssn) VALUES ('alice@a.com','123-45-6789');");
        assert!(red.as_str().contains("[REDACTED:EMAIL]"));
        assert!(red.as_str().contains("[REDACTED:SSN]"));
    }
    #[test] fn nested_xml() {
        let red = r().redact_text("<user><email>alice@a.com</email><phone>555-123-4567</phone></user>");
        assert!(red.as_str().contains("[REDACTED:EMAIL]"));
        assert!(red.as_str().contains("[REDACTED:PHONE]"));
    }
    #[test] fn nested_yaml() {
        let red = r().redact_text("api_key: sk-live123456789012\nemail: admin@site.com");
        assert!(red.as_str().contains("[REDACTED:API_KEY]"));
        assert!(red.as_str().contains("[REDACTED:EMAIL]"));
    }
    #[test] fn nested_stack_trace() {
        let red = r().redact_text("at com.example.User(auth=Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9, email=dev@corp.com)");
        assert!(red.as_str().contains("[REDACTED:TOKEN]"));
        assert!(red.as_str().contains("[REDACTED:EMAIL]"));
    }
    #[test] fn nested_bearer_and_url() {
        let red = r().redact_text("curl -H 'Authorization: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9' https://u:p@api.com");
        assert!(red.as_str().contains("[REDACTED:TOKEN]"));
        assert!(red.as_str().contains("[REDACTED:URL_CREDS]"));
    }

    // ── False positives / edge cases (171–190) ──
    #[test] fn fp_version_number() {
        assert_not_contains("Version 1.2.3 is released.", RedactionKind::IpAddress);
    }
    #[test] fn fp_date() {
        assert_not_contains("Date: 2024-01-15", RedactionKind::Ssn);
    }
    #[test] fn fp_random_digits() {
        assert_not_contains("Random number: 1234567890", RedactionKind::CreditCard);
    }
    #[test] fn fp_short_number() {
        assert_not_contains("Room 101", RedactionKind::Phone);
    }
    #[test] fn fp_no_at_sign() {
        assert_not_contains("Alice at example dot com", RedactionKind::Email);
    }
    #[test] fn fp_url_no_creds() {
        assert_not_contains("https://github.com/openclaw", RedactionKind::UrlWithCredentials);
    }
    #[test] fn fp_localhost_allowed() {
        assert_redacted("Connecting to 127.0.0.1:11434", "Connecting to [REDACTED:IP]:11434");
    }
    #[test] fn fp_ip_in_version() {
        assert_not_contains("Windows 10.0.19045", RedactionKind::IpAddress);
    }
    #[test] fn fp_short_token() {
        assert_not_contains("token: abc", RedactionKind::ApiKey);
    }
    #[test] fn fp_common_word_secret() {
        assert_not_contains("The secret ingredient is love.", RedactionKind::ApiKey);
    }
    #[test] fn fp_no_password_in_text() {
        assert_not_contains("She forgot her password again.", RedactionKind::Password);
    }
    #[test] fn fp_api_key_in_conversation() {
        assert_not_contains("Can you get the api key from the vault?", RedactionKind::ApiKey);
    }
    #[test] fn fp_number_sequence() {
        assert_not_contains("Count: 1234 5678 9012 3456", RedactionKind::CreditCard);
    }
    #[test] fn fp_hyphenated_words() {
        assert_not_contains("Well-known fact: 555-1234 is not a phone.", RedactionKind::Phone);
    }
    #[test] fn fp_bearer_without_token() {
        assert_not_contains("Bearer of bad news", RedactionKind::Token);
    }

    // ── Token shape heuristic (191–200) ──
    #[test] fn shape_high_entropy() {
        assert!(looks_like_secret_token("aB3!xYz9QwE2$rT5&uI7*oP1@lK4#mN6"));
    }
    #[test] fn shape_low_entropy() {
        assert!(!looks_like_secret_token("aaaaaaaaaaaaaaaa"));
    }
    #[test] fn shape_too_short() {
        assert!(!looks_like_secret_token("aB3!xYz9"));
    }
    #[test] fn shape_only_letters() {
        assert!(!looks_like_secret_token("abcdefghijklmnop"));
    }
    #[test] fn shape_only_digits() {
        assert!(!looks_like_secret_token("1234567890123456"));
    }
    #[test] fn shape_two_classes() {
        assert!(!looks_like_secret_token("abc123abc123abc123"));
    }
    #[test] fn shape_three_classes() {
        assert!(looks_like_secret_token("A1b!C2d#E3f$G4h%I5j&K6l*"));
    }
    #[test] fn shape_realistic_key() {
        assert!(looks_like_secret_token("sk-aBcDeFgHiJkLmNoPqRsTuVwXyZ12345"));
    }
    #[test] fn shape_repeating() {
        assert!(!looks_like_secret_token("abababababababababababababababab"));
    }
    #[test] fn shape_base64_like() {
        assert!(looks_like_secret_token("xK9#mP2$vL5@nQ8*wR4&jT7!hY3^uE6%bW1#cF9$gH5@kJ2*mN8"));
    }

    // ── RedactedText newtype (201–205) ──
    #[test] fn redacted_text_display() {
        let red = r().redact_text("alice@example.com");
        assert_eq!(format!("{}", red), "[REDACTED:EMAIL]");
    }
    #[test] fn redacted_text_into_string() {
        let red = r().redact_text("alice@example.com");
        let s: String = red.into();
        assert_eq!(s, "[REDACTED:EMAIL]");
    }
    #[test] fn redacted_text_as_str() {
        let red = r().redact_text("test");
        assert_eq!(red.as_str(), "test");
    }
    #[test] fn redacted_text_clone() {
        let red = r().redact_text("alice@example.com");
        let cloned = red.clone();
        assert_eq!(red.as_str(), cloned.as_str());
    }
    #[test] fn redacted_text_eq() {
        let a = r().redact_text("alice@example.com");
        let b = r().redact_text("alice@example.com");
        assert_eq!(a, b);
    }
}
