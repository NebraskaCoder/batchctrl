//! Build script for `batchctrl-core`. With the `protocol` feature it generates
//! the controller <-> runner gRPC code from `proto/` (at the repo root) into
//! Cargo's `OUT_DIR`, where `src/protocol.rs` includes it. Without the
//! feature it does nothing.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "protocol")]
    protocol::generate()?;
    Ok(())
}

#[cfg(feature = "protocol")]
mod protocol {
    use std::env;
    use std::error::Error;
    use std::path::PathBuf;

    /// The protocol's `.proto` files, relative to the `proto/` directory.
    const PROTO_FILES: &[&str] = &["batchctrl/runner/v1/runner.proto"];

    /// Compiles [`PROTO_FILES`] with `protox` (no system `protoc` needed) and
    /// generates prost messages plus tonic client and server code.
    pub fn generate() -> Result<(), Box<dyn Error>> {
        let proto_root = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?).join("../../proto");
        // Rebuild when any proto file changes (not on every Rust change).
        println!("cargo::rerun-if-changed={}", proto_root.display());
        let descriptors = protox::compile(PROTO_FILES, [&proto_root])?;
        tonic_prost_build::configure()
            // `map` fields as `BTreeMap`, like `StepCommand::env`: sorted, so
            // output and tests are deterministic.
            .btree_map(".")
            .compile_fds(descriptors)?;
        Ok(())
    }
}
