//! Corpus guard for the auth-free split of the admin BFF face.
//!
//! The generator classifies every route binding via the auth-free table
//! (`proto::AUTH_FREE`, the deployment's whitelist). This test pins BOTH
//! directions against the live corpus:
//!
//! * every whitelisted pair still exists as a route binding in the face —
//!   a dropped proto method would silently widen the gated set (a parity
//!   break);
//! * nothing beyond the whitelist classifies public — a table typo would
//!   silently expose a protected endpoint (a security break);
//! * the public binding counts match, so `additional_bindings` of a
//!   whitelisted operation stay exempt with their primary binding.

use std::collections::BTreeSet;

/// The admin face's expected public pairs — the admin BFF's whitelist
/// registrations, verbatim (the reference's `rpc.AddWhiteList(...)`;
/// the SCIM 2.0 directory entries are absent by design — the SCIM
/// server face is an unported extension seam this phase).
const ADMIN_EXPECTED: &[(&str, &str)] = &[
    ("admin.service.v1.AuthenticationService", "Login"),
    ("admin.service.v1.MfaService", "StartMFAChallenge"),
    ("admin.service.v1.MfaService", "VerifyMFAChallenge"),
    ("admin.service.v1.AuthenticationService", "Capabilities"),
    ("admin.service.v1.AuthenticationService", "GetLoginLockout"),
    ("admin.service.v1.AuthenticationService", "SsoAuthorize"),
    ("admin.service.v1.AuthenticationService", "SsoCallback"),
    ("admin.service.v1.AuthenticationService", "SendRegisterCode"),
    ("admin.service.v1.AuthenticationService", "RegisterByCode"),
    ("admin.service.v1.AuthenticationService", "SendLoginOtpCode"),
    ("admin.service.v1.AuthenticationService", "LoginByOtp"),
    (
        "admin.service.v1.AuthenticationService",
        "StartPasskeyLogin",
    ),
    (
        "admin.service.v1.AuthenticationService",
        "CompletePasskeyLogin",
    ),
    (
        "admin.service.v1.AuthenticationService",
        "SendPasswordResetCode",
    ),
    (
        "admin.service.v1.AuthenticationService",
        "ResetPasswordByCode",
    ),
    ("admin.service.v1.FederationService", "ListEnabledProviders"),
    ("admin.service.v1.FederationService", "Authorize"),
    ("admin.service.v1.FederationService", "Callback"),
    ("admin.service.v1.FederationService", "CallbackGet"),
    ("admin.service.v1.InvitationService", "GetInvitation"),
    ("admin.service.v1.InvitationService", "AcceptInvitation"),
    ("admin.service.v1.TenantService", "GetBranding"),
];

fn public_of(routes: &[proto::gen_admin::routes::RouteSpec]) -> (BTreeSet<(&str, &str)>, usize) {
    let mut public: BTreeSet<(&str, &str)> = BTreeSet::new();
    let mut bindings = 0usize;
    for route in routes {
        if proto::AUTH_FREE
            .iter()
            .any(|(s, m)| *s == route.service_fq && *m == route.method_name)
        {
            public.insert((route.service_fq, route.method_name));
            bindings += 1;
        }
    }
    (public, bindings)
}

#[test]
fn auth_free_routes_match_the_go_whitelist() {
    let (admin_public, admin_bindings) = public_of(proto::gen_admin::routes::ROUTES);
    let admin_expected: BTreeSet<(&str, &str)> = ADMIN_EXPECTED.iter().copied().collect();
    assert_eq!(
        admin_public, admin_expected,
        "the admin public route set diverged from the auth-free set"
    );
    assert_eq!(
        admin_bindings,
        ADMIN_EXPECTED.len(),
        "the admin public binding count diverged (additional_bindings drift)"
    );
}

/// The shadow set: bindings a first-match mux absorbs never reach (an
/// earlier same-method pattern route absorbs their paths), so the mounts
/// skip them. Pinned — contract drift that adds or removes a shadow must
/// land here consciously.
#[test]
fn shadowed_routes_match_the_registered_set() {
    // (method, path) pairs in route-table order — the table index rides
    // along in the failure printout only (it shifts with every vintage
    // growth, so it must not be part of the pinned invariant).
    let admin_observed: Vec<(&str, &str)> = proto::gen_admin::routes::ROUTES
        .iter()
        .filter(|r| r.shadowed)
        .map(|r| (r.method, r.path))
        .collect();
    // i_api.proto: /admin/v1/apis/{id} (GET, registered earlier in the
    // same file) absorbs the walk-route literal path. i_relation_tuple.proto:
    // /admin/v1/relation-tuples/{...} (GET, earlier) absorbs the Check
    // literal path the same way — the reference's radix router serves both
    // (literal beats pattern); the hand-mount precedent applies when these
    // faces land (the CMS walk-route form).
    let admin_expected: Vec<(&str, &str)> = vec![
        ("GET", "/admin/v1/apis/walk-route"),
        ("GET", "/admin/v1/relation-tuples/check"),
    ];
    assert_eq!(
        admin_observed, admin_expected,
        "the admin shadow set diverged (registration-order or path-shape drift)"
    );
}
