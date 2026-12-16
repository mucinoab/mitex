//! Provides embedded command specifications for MiTeX.

use mitex_spec::{CommandSpec, CommandSpecRepr};

/// The canonical prebuilt spec from 0.2.8 (artifacts commit 303ec417),
/// or an explicitly requested local rebuild from the Typst sources.
pub static DEFAULT_SPEC: once_cell::sync::Lazy<CommandSpec> = once_cell::sync::Lazy::new(|| {
    #[cfg(not(feature = "generate"))]
    let json = include_str!("../assets/spec/default.json");
    #[cfg(feature = "generate")]
    let json = include_str!(concat!(
        env!("OUT_DIR"),
        "/mitex-artifacts/spec/default.json"
    ));
    let spec: CommandSpecRepr = serde_json::from_str(json).expect("invalid embedded MiTeX spec");
    CommandSpec::new(spec.commands)
});
