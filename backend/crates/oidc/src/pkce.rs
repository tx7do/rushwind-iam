//! PKCE（RFC 7636）——verifier 语法与 S256/plain 校验（Go 侧 keys.go 的
//! VerifyPKCE 独立成模块）。

/// S256 method name（RFC 7636 §4.2）。
pub const S256_METHOD: &str = "S256";
/// plain method name（RFC 7636 §4.4 退化形态，仅保留兼容）。
pub const PLAIN_METHOD: &str = "plain";

/// BASE64URL(SHA256(verifier))（RFC 7636 §4.2）。
pub fn s256_challenge(verifier: &str) -> String {
    use base64::Engine as _;
    use sha2::Digest as _;
    let digest = sha2::Sha256::digest(verifier.as_bytes());
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(digest)
}

/// 校验 code_verifier 与授权时登记的 challenge 是否匹配（RFC 7636 §4.6）。
/// method 为空按 RFC 7636 §4.4.1 默认 plain 处理。
pub fn verify(challenge: &str, method: &str, verifier: &str) -> bool {
    if challenge.is_empty() || verifier.is_empty() || !verifier_syntax_ok(verifier) {
        return false;
    }
    match method {
        "" | PLAIN_METHOD => challenge == verifier,
        S256_METHOD => challenge == s256_challenge(verifier),
        _ => false,
    }
}

/// verifier 语法校验（RFC 7636 §4.1）：43~128 字符，非保留字符集。
pub fn verifier_syntax_ok(verifier: &str) -> bool {
    let len = verifier.len();
    if !(43..=128).contains(&len) {
        return false;
    }
    verifier
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'.' | b'_' | b'~'))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 7636 Appendix B 的 S256 样例（verifier→challenge 官方测试向量）。
    #[test]
    fn s256_matches_the_rfc_appendix_b_vector() {
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        assert_eq!(
            s256_challenge(verifier),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn verify_accepts_the_declared_method_only() {
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let challenge = s256_challenge(verifier);
        assert!(verify(&challenge, S256_METHOD, verifier));
        // method 为空默认 plain：S256 challenge 对 plain 比较不成立。
        assert!(!verify(&challenge, "", verifier));
        assert!(!verify(&challenge, PLAIN_METHOD, verifier));
        assert!(!verify(&challenge, "unknown", verifier));
    }

    #[test]
    fn plain_matches_verbatim() {
        let v = "plain-verifier-plain-verifier-plain-verifier-plain-verifier";
        assert!(verify(v, PLAIN_METHOD, v));
        assert!(verify(v, "", v));
        assert!(!verify(v, PLAIN_METHOD, &format!("{v}x")));
    }

    #[test]
    fn verifier_grammar_bounds_and_charset() {
        let min = "a".repeat(43);
        let max = "a".repeat(128);
        assert!(verifier_syntax_ok(&min));
        assert!(verifier_syntax_ok(&max));
        assert!(!verifier_syntax_ok(&"a".repeat(42)));
        assert!(!verifier_syntax_ok(&"a".repeat(129)));
        assert!(!verifier_syntax_ok(&format!("{min}&"))); // 保留字符集外
    }

    #[test]
    fn empty_sides_refuse() {
        let v = "a".repeat(43);
        assert!(!verify("", S256_METHOD, &v));
        assert!(!verify("challenge", S256_METHOD, ""));
    }
}
