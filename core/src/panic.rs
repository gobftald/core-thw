//! Panic support in the standard library.

//# 3
#![stable(feature = "core_panic_info", since = "1.41.0")]

//# 5
mod location;
mod panic_info;

//# 9
#[stable(feature = "panic_hooks", since = "1.10.0")]
pub use self::location::Location;
//# 11
#[stable(feature = "panic_hooks", since = "1.10.0")]
pub use self::panic_info::PanicInfo;

//# 46
#[doc(hidden)]
#[unstable(feature = "edition_panic", issue = "none", reason = "use panic!() instead")]
#[allow_internal_unstable(panic_internals, const_format_args)]
#[rustc_diagnostic_item = "core_panic_2021_macro"]
#[rustc_macro_transparency = "semitransparent"]
pub macro panic_2021 {
    () => (
        $crate::panicking::panic("explicit panic")
    ),
    // Special-case the single-argument case for const_panic.
    //# "{}" with zero surrounding text!
    ("{}", $arg:expr $(,)?) => ({
        $crate::panicking::panic_display(&$arg);
    }),
    ($($t:tt)+) => ({
        // Semicolon to prevent temporaries inside the formatting machinery from
        // being considered alive in the caller after the panic_fmt call.
        //# $crate::const_format_args!(...) (a compiler built-in syntax extension in
        //# rustc_builtin_macros) lowers your format string and arguments into
        //# core::fmt::Arguments::new_v1(pieces, args) (or Arguments::new_v1_formatted(...)
        //# if there are width/precision placeholders, or Arguments::from_str(...)
        //# if there are zero arguments).
        //#
        //# Why const_format_args!
        //# - In Rust 2021+, you are allowed to write const { panic!("invalid config") }
        //# or call panic!("bad value: {}", x) inside a const fn.
        //# - Regular format_args! historically allowed non-const runtime formatting operations
        //# (like calling Display::fmt on arbitrary runtime types), which the compiler rejects
        //# inside const contexts.
        //# - const_format_args! is a compiler built-in macro (#[rustc_builtin_macro]) that
        //# produces core::fmt::Arguments using const-compatible lowering—allowing panic! to
        //# work seamlessly in both const evaluation and normal runtime code without needing
        //# two separate panic! macros.
        $crate::panicking::panic_fmt($crate::const_format_args!($($t)+));
    }),
}

//# 148
/// Helper macro for panicking in a `const fn`.
/// Invoke as:
/// ```rust,ignore (just an example)
/// core::macros::const_panic!("boring message", "flavored message {a} {b:?}", a: u32 = foo.len(), b: Something = bar);
/// ```
/// where the first message will be printed in const-eval,
/// and the second message will be printed at runtime.
// All uses of this macro are FIXME(const-hack).
#[unstable(feature = "panic_internals", issue = "none")]
#[doc(hidden)]
//# 158
pub macro const_panic {
    ($const_msg:literal, $runtime_msg:literal, $($arg:ident : $ty:ty = $val:expr),* $(,)?) => {{
        /*
        // Wrap call to `const_eval_select` in a function so that we can
        // add the `rustc_allow_const_fn_unstable`. This is okay to do
        // because both variants will panic, just with different messages.
        #[rustc_allow_const_fn_unstable(const_eval_select)]
        #[inline(always)] // inline the wrapper
        #[track_caller]
        const fn do_panic($($arg: $ty),*) -> ! {
            $crate::intrinsics::const_eval_select!(
                @capture { $($arg: $ty = $arg),* } -> !:
                #[noinline]
                if const #[track_caller] #[inline] { // Inline this, to prevent codegen
                    $crate::panic!($const_msg)
                } else #[track_caller] { // Do not inline this, it makes perf worse
                    $crate::panic!($runtime_msg)
                }
            )
        }

        do_panic($($val),*)
        */
        crate::panicking::panic($const_msg)
    }},
    // We support leaving away the `val` expressions for *all* arguments
    // (but not for *some* arguments, that's too tricky).
    ($const_msg:literal, $runtime_msg:literal, $($arg:ident : $ty:ty),* $(,)?) => {
        $crate::panic::const_panic!(
            $const_msg,
            $runtime_msg,
            $($arg: $ty = $arg),*
        )
    },
}
