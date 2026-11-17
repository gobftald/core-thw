/// Definitions of built-in macros.
///
/// Most of the macro properties (stability, visibility, etc.) are taken from the source code here,
/// with exception of expansion functions transforming macro inputs into outputs,
/// those functions are provided by the compiler.
pub(crate) mod builtin {
    //# 1613
    /// Attribute macro used to apply derive macros.
    ///
    /// See [the reference] for more info.
    ///
    /// [the reference]: ../../../reference/attributes/derive.html
    #[stable(feature = "rust1", since = "1.0.0")]
    //# Internal compiler attribute that connects a macro_rules! declaration in core to
    //# a hardcoded macro expander built directly into the rustc compiler binary.
    //#
    //# Some macros in Rust cannot be implemented using normal macro_rules! pattern matching
    //# because they require direct access to compiler internals—such as file system paths, line
    //# numbers, environment variables, inline assembly parsing, or #[derive(...)] code generation:
    //# - Built-in derives: #[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, 
    //# Default)] (declared in core/src/marker.rs, core/src/clone.rs, core/src/fmt/mod.rs, etc.).
    //# - Source & environment inspection: file!(), line!(), column!(), module_path!(), env!(),
    //# option_env!(), include!(), include_str!(), include_bytes!().
    //# - Codegen & formatting: asm!(), global_asm!(), format_args!(), concat!(), stringify!(),
    //# compile_error!(), cfg!().
    #[rustc_builtin_macro]
    //# 1620
    pub macro derive($item:item) {
        /* compiler built-in */
    }

    //# 1624
    /// Attribute macro used to apply derive macros for implementing traits
    /// in a const context.
    ///
    /// See [the reference] for more info.
    ///
    /// [the reference]: ../../../reference/attributes/derive.html
    #[unstable(feature = "derive_const", issue = "118304")]
    #[rustc_builtin_macro]
    //# 1632
    pub macro derive_const($item:item) {
        /* compiler built-in */
    }
}