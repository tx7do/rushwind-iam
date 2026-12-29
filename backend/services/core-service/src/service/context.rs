//! The operator/tenant metadata extraction — the reference's
//! `pkg/metadata` position. The admin BFF stamps `x-user-id` /
//! `x-tenant-id` (`x-md-global-tenant-id` 优先) onto its outbound gRPC
//! calls; services read them ONLY through these helpers.

/// The bearer token off the incoming gRPC metadata (the authorization
/// header).
pub fn bearer_from_metadata(metadata: &tonic::metadata::MetadataMap) -> Option<String> {
    let value = metadata.get("authorization")?;
    let value = value.to_str().ok()?;
    let value = value.trim();
    if let Some(rest) = value
        .strip_prefix("Bearer ")
        .or_else(|| value.strip_prefix("bearer "))
    {
        let rest = rest.trim();
        if !rest.is_empty() {
            return Some(rest.to_string());
        }
    }
    None
}

/// The caller's user id off the forwarded metadata (0 = platform/system).
pub fn operator_of(metadata: &tonic::metadata::MetadataMap) -> i64 {
    metadata
        .get("x-user-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

/// The caller's tenant: `x-md-global-tenant-id` first, `x-tenant-id`
/// fallback (the framework's trusted-global convention).
pub fn tenant_of(metadata: &tonic::metadata::MetadataMap) -> i64 {
    for key in ["x-md-global-tenant-id", "x-tenant-id"] {
        if let Some(v) = metadata
            .get(key)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok())
        {
            return v;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use tonic::metadata::MetadataMap;

    #[test]
    fn bearer_reads_the_authorization_header() {
        let mut md = MetadataMap::new();
        md.insert("authorization", "Bearer abc.def.ghi".parse().unwrap());
        assert_eq!(bearer_from_metadata(&md).as_deref(), Some("abc.def.ghi"));
        md.insert("authorization", "bearer  spaced ".parse().unwrap());
        assert_eq!(bearer_from_metadata(&md).as_deref(), Some("spaced"));
        // 非 bearer 形态与缺失一律 None。
        md.insert("authorization", "Basic xyz".parse().unwrap());
        assert_eq!(bearer_from_metadata(&md), None);
        assert_eq!(bearer_from_metadata(&MetadataMap::new()), None);
    }

    #[test]
    fn operator_and_tenant_read_the_forwarded_ids() {
        let mut md = MetadataMap::new();
        assert_eq!(operator_of(&md), 0);
        assert_eq!(tenant_of(&md), 0);
        md.insert("x-user-id", "7".parse().unwrap());
        md.insert("x-tenant-id", "3".parse().unwrap());
        assert_eq!(operator_of(&md), 7);
        assert_eq!(tenant_of(&md), 3);
        // trusted-global 优先。
        md.insert("x-md-global-tenant-id", "9".parse().unwrap());
        assert_eq!(tenant_of(&md), 9);
    }
}
