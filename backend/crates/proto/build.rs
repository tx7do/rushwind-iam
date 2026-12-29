//! iam-proto build — the config face. The engine (the buf compile of
//! the api workspace yielding both the source-free annotated closure
//! and, by filtered decode, the prost+pbjson types with the tonic
//! service generator, plus the per-BFF gen-http route surfaces) lives
//! in `rushwind-proto-build`; this file carries the deployment's
//! knobs: the dependency data files, the whitelist union, and the one
//! BFF face (IAM has a single admin BFF — no app face).
//!
//! `redact_plan_expr` stays `None`: the IAM contract carries its
//! redaction options under the `redact.v3` package while the framework's
//! plan builder resolves the `redact` (v1) extension set — building the
//! plan here would silently resolve to an empty one, so no static
//! redaction threads the mounts until the framework grows v3 support.

include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/auth_free.rs"));

fn main() -> Result<(), Box<dyn std::error::Error>> {
    rushwind_proto_build::run(rushwind_proto_build::Build {
        manifest_dir: std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")),
        dep_data_files: &["pagination/v1/pagination.proto"],
        auth_free: AUTH_FREE,
        redact_plan_expr: None,
        proto_module_path: "crate::proto",
        pool_expr: "crate::pool()",
        tonic: true,
        faces: &[rushwind_proto_build::Face {
            label: "admin",
            module_file: "admin_gen.rs",
            root_prefix: Some("admin/service/v1/"),
            module_path: Some("crate::gen_admin::"),
        }],
    })
}
