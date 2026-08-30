//! Provides embedded command specifications for MiTeX.

use mitex_spec::{CommandSpec, CommandSpecRepr};

/// The default command specification.
///
/// See [Reproducing Default Command Specification][repro-default] for more
/// information.
///
/// [repro-default]: https://github.com/mitex-rs/artifacts/blob/main/README.md#default-command-specification-since-v011
pub static DEFAULT_SPEC: once_cell::sync::Lazy<CommandSpec> = once_cell::sync::Lazy::new(|| {
    let repr: CommandSpecRepr = serde_json::from_str(include_str!(concat!(
        env!("OUT_DIR"),
        "/mitex-artifacts/spec/default.json"
    )))
    .expect("embedded default.json is valid CommandSpecRepr JSON");
    CommandSpec::new(repr.commands)
});
