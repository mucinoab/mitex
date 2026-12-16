mod converter;

#[cfg(feature = "tooling")]
pub use mitex_parser::command_preludes;
#[cfg(feature = "macros")]
use mitex_parser::parse;
use mitex_parser::parse_without_macro;
pub use mitex_parser::spec::*;

use converter::convert_inner;
use converter::LaTeXMode;

#[cfg(feature = "text")]
pub fn convert_text(input: &str, spec: Option<CommandSpec>) -> Result<String, String> {
    #[cfg(not(feature = "macros"))]
    let parse = parse_without_macro;
    convert_inner(input, LaTeXMode::Text, spec, parse)
}

#[cfg(feature = "macros")]
pub fn convert_math(input: &str, spec: Option<CommandSpec>) -> Result<String, String> {
    convert_inner(input, LaTeXMode::Math, spec, parse)
}

/// Convert math without expanding user-defined macros.
pub fn convert_math_no_macro(input: &str, spec: Option<CommandSpec>) -> Result<String, String> {
    convert_inner(input, LaTeXMode::Math, spec, parse_without_macro)
}
