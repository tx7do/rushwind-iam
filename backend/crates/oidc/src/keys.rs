//! JWKS（RFC 7517）与 RSA 私钥 PEM 解析——单 RS256 签名密钥；kid 必须稳定
//! （默认 [`DEFAULT_KEY_ID`]），轮换密钥时旧 kid 保留双条目过渡。

use base64::Engine as _;
use rsa::pkcs1::DecodeRsaPrivateKey;
use rsa::pkcs8::DecodePrivateKey;
use rsa::traits::PublicKeyParts as _;
use rsa::{RsaPrivateKey, RsaPublicKey};

/// 默认签名密钥 ID；轮换时引入新 kid、旧 kid 保留至过渡期结束。
pub const DEFAULT_KEY_ID: &str = "iam-signing-key-1";

/// 单个 JWK（RSA 公钥）。
#[derive(Debug, serde::Serialize)]
pub struct JwksKey {
    pub kty: &'static str,  // RSA
    pub use_: &'static str, // sig
    #[serde(rename = "kid")]
    pub kid: String,
    pub alg: &'static str, // RS256
    pub n: String,         // modulus, base64url(无填充)
    pub e: String,         // exponent, base64url(无填充)
}

/// JWKS 密钥集文档。
#[derive(Debug, serde::Serialize)]
pub struct Jwks {
    pub keys: Vec<JwksKey>,
}

/// 解析 PEM 编码的 RSA 私钥（PKCS#1 或 PKCS#8）。
pub fn parse_private_key_pem(pem_data: &str) -> Result<RsaPrivateKey, String> {
    // 先试 PKCS#8，再退 PKCS#1（兼容两种生成方式）。
    RsaPrivateKey::from_pkcs8_pem(pem_data.trim())
        .or_else(|_| RsaPrivateKey::from_pkcs1_pem(pem_data.trim()))
        .map_err(|e| format!("oidc: private key pem decode failed: {e}"))
}

/// 由 RSA 公钥构建 JWKS 文档（公钥可安全公开，经 /jwks.json 暴露）。
pub fn build_jwks(key: &RsaPublicKey, kid: &str) -> Jwks {
    build_jwks_multi(std::slice::from_ref(key), &[kid])
}

/// 多密钥 JWKS（轮换过渡期：主 + 上一代并存，双条目输出）。
pub fn build_jwks_multi(keys: &[RsaPublicKey], kids: &[&str]) -> Jwks {
    debug_assert_eq!(keys.len(), kids.len(), "jwks key/kid set must pair");
    let doc_keys = keys
        .iter()
        .zip(kids)
        .map(|(k, kid)| {
            let e_bytes = big_endian_u32(k.e());
            JwksKey {
                kty: "RSA",
                use_: "sig",
                kid: if kid.is_empty() {
                    DEFAULT_KEY_ID.to_string()
                } else {
                    (*kid).to_string()
                },
                alg: "RS256",
                n: base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(k.n().to_bytes_be()),
                e: base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(e_bytes),
            }
        })
        .collect();
    Jwks { keys: doc_keys }
}

/// JWKS 序列化为响应体（compact JSON——协议文档无空白）。
pub fn jwks_json(doc: &Jwks) -> String {
    serde_json::to_string(doc).expect("jwks must serialize")
}

/// 生成新的 RSA-2048 密钥对并输出 PEM（部署引导/测试用）。
/// 返回 (privatePEM, publicPEM)。
pub fn generate_key_pem() -> Result<(String, String), String> {
    use rsa::pkcs1::EncodeRsaPrivateKey;
    use rsa::pkcs8::EncodePublicKey;
    let mut rng = rand::thread_rng();
    let key =
        RsaPrivateKey::new(&mut rng, 2048).map_err(|e| format!("oidc: generate rsa key: {e}"))?;
    let private_pem = key
        .to_pkcs1_pem(rsa::pkcs1::LineEnding::LF)
        .map_err(|e| format!("oidc: encode private pem: {e}"))?
        .to_string();
    let public_pem = rsa::RsaPublicKey::from(&key)
        .to_public_key_pem(rsa::pkcs8::LineEnding::LF)
        .map_err(|e| format!("oidc: encode public pem: {e}"))?;
    Ok((private_pem, public_pem))
}

/// RSA 指数（通常 65537）的大端字节（JWK e 参数，去掉前导零）。
fn big_endian_u32(value: &rsa::BigUint) -> Vec<u8> {
    let bytes = value.to_bytes_be();
    match bytes.iter().position(|b| *b != 0) {
        Some(first) => bytes[first..].to_vec(),
        None => vec![0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rsa::pkcs8::DecodePublicKey as _;

    #[test]
    fn generate_parse_and_jwks_round_trip() {
        let (private_pem, public_pem) = generate_key_pem().unwrap();
        let key = parse_private_key_pem(&private_pem).unwrap();
        let public = RsaPublicKey::from_public_key_pem(&public_pem).unwrap();
        assert_eq!(key.n(), public.n(), "the pair must share the modulus");

        let doc = build_jwks(&public, "");
        assert_eq!(doc.keys.len(), 1);
        let k = &doc.keys[0];
        assert_eq!(k.kid, DEFAULT_KEY_ID);
        assert_eq!(k.kty, "RSA");
        assert_eq!(k.alg, "RS256");
        // e = 65537 → 0x010001 → base64url("AQAB")。
        assert_eq!(k.e, "AQAB");
        // JSON 走通。
        let json = jwks_json(&doc);
        assert!(json.contains("\"kid\":\"iam-signing-key-1\""), "{json}");
    }

    #[test]
    fn pem_parse_rejects_non_rsa_and_garbage() {
        assert!(parse_private_key_pem("not a pem").is_err());
        assert!(parse_private_key_pem("").is_err());
    }
}
