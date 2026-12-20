//! Panic support for core
//!
//! In core, panicking is always done with a message, resulting in a `core::panic::PanicInfo`
//! containing a `fmt::Arguments`. In std, however, panicking can be done with panic_any, which
//! throws a `Box<dyn Any>` containing any type of value. Because of this,
//! `std::panic::PanicHookInfo` is a different type, which contains a `&dyn Any` instead of a
//! `fmt::Arguments`. std's panic handler will convert the `fmt::Arguments` to a `&dyn Any`
//! containing either a `&'static str` or `String` containing the formatted message.
//!
//! The core library cannot define any panic handler, but it can invoke it.
//! This means that the functions inside of core are allowed to panic, but to be
//! useful an upstream crate must define panicking for core to use. The current
//! interface for panicking is:
//!
//! ```
//! fn panic_impl(pi: &core::panic::PanicInfo<'_>) -> !
//! # { loop {} }
//! ```
//!
//! This module contains a few other panicking functions, but these are just the
//! necessary lang items for the compiler. All panics are funneled through this
//! one function. The actual symbol is declared through the `#[panic_handler]` attribute.

//# 24
#![allow(dead_code)]
#![unstable(
    feature = "panic_internals",
    reason = "internal details of the implementation of the `panic!` and related macros",
    issue = "none"
)]

//# 31
use crate::fmt;
use crate::intrinsics::const_eval_select;
use crate::panic::{Location, PanicInfo};

//# 35
#[cfg(feature = "panic_immediate_abort")]
//# Declares an unnamed constant (_) whose initializer expression is evaluated
//# by rustc at compile time (without polluting the namespace or emitting any
//# runtime code/data into your binary).
//#
//# f cfg!(panic = "abort") is false, assert! triggers a const panic during
//# compilation (error[E0080]: evaluation of constant value failed:
//# panic_immediate_abort requires -C panic=abort), preventing invalid
//# combinations of unwinding and immediate abort.
#[cfg(feature = "panic_immediate_abort")]
//# 36
const _: () = assert!(cfg!(panic = "abort"), "panic_immediate_abort requires -C panic=abort");

//# 38
// First we define the two main entry points that all panics go through.
// In the end both are just convenience wrappers around `panic_impl`.

//# 41
/// The entry point for panicking with a formatted message.
///
/// This is designed to reduce the amount of code required at the call
/// site as much as possible (so that `panic!()` has as low an impact
/// on (e.g.) the inlining of other functions as possible), by moving
/// the actual formatting into this shared place.
// If panic_immediate_abort, inline the abort call,
// otherwise avoid inlining because of it is cold path.
#[cfg_attr(not(feature = "panic_immediate_abort"), inline(never), cold)]
#[cfg_attr(feature = "panic_immediate_abort", inline)]
//# Passes the caller's core::panic::Location (file!(), line!(), column!())
//# implicitly into panic_fmt so PanicInfo::location() reports where assert!
//# or panic! failed rather than pointing inside core/src/panicking.rs.
#[track_caller]
//# When rustc evaluates a const expression (like const X: i32 = 10.clamp(5, 2);),
//# it runs your code inside its built-in compile-time interpreter (Miri).
//# - At Compile Time: Miri does not execute the Rust lines inside panic_fmt's
//# { ... } body. Because panic_fmt has #[lang = "panic_fmt"], the moment Miri
//# sees a call to panic_fmt(fmt), Miri intercepts the call, reads the
//# fmt::Arguments directly from interpreter memory, prints the message as a
//# compiler error (error[E0080]), and aborts compilation.
//# - At Runtime: Miri is not involved at all. rustc compiles the { ... } body
//# of panic_fmt into normal RISC-V machine code—building a PanicInfo and calling
//# rust_begin_unwind (#[panic_handler]).
#[lang = "panic_fmt"] // needed for const-evaluated panics
//# Tells rustc not to reject the non-const runtime calls inside panic_fmt's
//# body (rust_begin_unwind), since const-eval intercepts #[lang = "panic_fmt"]
//# before executing its body.
#[rustc_do_not_const_check] // hooked by const-eval //# so it does not need to use const_eval_select! macro
//# Permits stable const fns (such as Ord::clamp or Option::unwrap) to call
//# panic_fmt indirectly via assert!/panic!, while keeping direct calls to
//# core::panicking::panic_fmt gated behind #[unstable(feature = "panic_internals")].
#[rustc_const_stable_indirect] // must follow stable const rules since it is exposed to stable
//# Who Calls It & When:
//# 1. panic!("msg {}", x) macro (expands to $crate::panicking::panic_fmt($crate::format_args!(...))).
//# 2. .unwrap() / .expect() / assert_eq! (via panic_display / assert_failed, which call panic_fmt).
//# 3. Compiler-generated runtime checks (bounds checks, integer overflow, null pointer checks) when
//# formatting a diagnostic message.
//# 55
pub const fn panic_fmt(fmt: fmt::Arguments<'_>) -> ! {
    if cfg!(feature = "panic_immediate_abort") {
        super::intrinsics::abort()
    }

    // NOTE This function never crosses the FFI boundary; it's a Rust-to-Rust call
    // that gets resolved to the `#[panic_handler]` function.
    unsafe extern "Rust" {
        #[lang = "panic_impl"]
        fn panic_impl(pi: &PanicInfo<'_>) -> !;
    }

    let pi = PanicInfo::new(
        &fmt,
        Location::caller(),
        /* can_unwind */ true,
        /* force_no_backtrace */ false,
    );

    // SAFETY: `panic_impl` is defined in safe Rust code and thus is safe to call.
    unsafe { panic_impl(&pi) }
}

//# 78
/// Like `panic_fmt`, but for non-unwinding panics.
///
/// Has to be a separate function so that it can carry the `rustc_nounwind` attribute.
#[cfg_attr(not(feature = "panic_immediate_abort"), inline(never), cold)]
#[cfg_attr(feature = "panic_immediate_abort", inline)]
#[track_caller]
// This attribute has the key side-effect that if the panic handler ignores `can_unwind`
// and unwinds anyway, we will hit the "unwinding out of nounwind function" guard,
// which causes a "panic in a function that cannot unwind".
#[rustc_nounwind]
#[rustc_const_stable_indirect] // must follow stable const rules since it is exposed to stable
#[rustc_allow_const_fn_unstable(const_eval_select)]
//# 90
pub const fn panic_nounwind_fmt(fmt: fmt::Arguments<'_>, force_no_backtrace: bool) -> ! {
    const_eval_select!(
        @capture { fmt: fmt::Arguments<'_>, force_no_backtrace: bool } -> !:
        if const #[track_caller] {
            // We don't unwind anyway at compile-time so we can call the regular `panic_fmt`.
            panic_fmt(fmt)
        } else #[track_caller] {
            if cfg!(feature = "panic_immediate_abort") {
                super::intrinsics::abort()
            }

            // NOTE This function never crosses the FFI boundary; it's a Rust-to-Rust call
            // that gets resolved to the `#[panic_handler]` function.
            unsafe extern "Rust" {
                #[lang = "panic_impl"]
                fn panic_impl(pi: &PanicInfo<'_>) -> !;
            }

            // PanicInfo with the `can_unwind` flag set to false forces an abort.
            let pi = PanicInfo::new(
                &fmt,
                Location::caller(),
                /* can_unwind */ false,
                force_no_backtrace,
            );

            // SAFETY: `panic_impl` is defined in safe Rust code and thus is safe to call.
            unsafe { panic_impl(&pi) }
        }
    )
}

//# 122
// Next we define a bunch of higher-level wrappers that all bottom out in the two core functions
// above.

//# 125
/// The underlying implementation of core's `panic!` macro when no formatting is used.
// Never inline unless panic_immediate_abort to avoid code
// bloat at the call sites as much as possible.
#[cfg_attr(not(feature = "panic_immediate_abort"), inline(never), cold)]
#[cfg_attr(feature = "panic_immediate_abort", inline)]
#[track_caller]
#[rustc_const_stable_indirect] // must follow stable const rules since it is exposed to stable
#[lang = "panic"] // used by lints and miri for panics
//# Who Calls It & When:
//# 1. const_panic! macro in runtime fallback mode.
//# 2. rustc-inserted abort-on-panic guards when a panic happens inside Drop while already unwinding,
//# across a non-unwinding extern "C" function boundary, or inside #[rustc_nounwind] functions (e.g.,
//# panic_cannot_unwind / panic_in_cleanup).
//# 133
pub const fn panic(expr: &'static str) -> ! {
    // Use Arguments::new_const instead of format_args!("{expr}") to potentially
    // reduce size overhead. The format_args! macro uses str's Display trait to
    // write expr, which calls Formatter::pad, which must accommodate string
    // truncation and padding (even though none is used here). Using
    // Arguments::new_const may allow the compiler to omit Formatter::pad from the
    // output binary, saving up to a few kilobytes.
    // However, this optimization only works for `'static` strings: `new_const` also makes this
    // message return `Some` from `Arguments::as_str`, which means it can become part of the panic
    // payload without any allocation or copying. Shorter-lived strings would become invalid as
    // stack frames get popped during unwinding, and couldn't be directly referenced from the
    // payload.
    //#
    //# Why we consctruct Arguments since if we use panic_immediate_abort
    //# panic_fmt will drop it?
    //#
    //# Although at compile time (MIR generation), panic constructs Arguments::new_const(&[expr])
    //# before calling panic_fmt, which creates a small temporary struct in the MIR before
    //# optimization; however, in --release builds (or whenever panic_immediate_abort is active),
    //# LLVM's dead-code elimination deletes that unused Arguments struct completely so 0 bytes
    //# of argument-building code survive into your final RISC-V machine code.
    //# - In debug builds (opt-level = 0) without panic_immediate_abort: panic does materialize
    //# the 2-word fmt::Arguments struct on the stack (pieces pointer + length) before jumping
    //# to panic_fmt, which is tiny (a couple of lui/addi instructions) and keeps debug compile
    //# times fast.
    //# - With panic_immediate_abort (or --release): Because panic_fmt under panic_immediate_abort
    //# ignores its fmt: fmt::Arguments<'_> parameter and immediately calls core::intrinsics::abort()
    //# (unimp), LLVM sees that Arguments::new_const(&[expr]) is never read and eliminates both the
    //# struct and the string literal completely (--gc-sections / LTO drops the unused string from 
    //# .rodata too).
    //#
    //# Routing panic, panic_nounwind, and panic_display all through panic_fmt means
    //# core::panicking only needs one #[cfg(feature = "panic_immediate_abort")] and
    //# const_eval_select branch in a single place rather than duplicating it across 15+ panic
    //# helpers (panic_bounds_check, panic_div_by_zero, etc.).
    panic_fmt(fmt::Arguments::new_const(&[expr]));
}

//# 148
// We generate functions for usage by compiler-generated assertions.
//
// Placing these functions in libcore means that all Rust programs can generate a jump into this
// code rather than expanding to panic("...") above, which adds extra bloat to call sites (for the
// constant string argument's pointer and length).
//
// This is especially important when this code is called often (e.g., with -Coverflow-checks) for
// reducing binary size impact.
//# 156
macro_rules! panic_const {
    ($($lang:ident = $message:expr,)+) => {
        $(
            /// This is a panic called with a message that's a result of a MIR-produced Assert.
            //
            // never inline unless panic_immediate_abort to avoid code
            // bloat at the call sites as much as possible
            #[cfg_attr(not(feature = "panic_immediate_abort"), inline(never), cold)]
            #[cfg_attr(feature = "panic_immediate_abort", inline)]
            #[track_caller]
            #[rustc_const_stable_indirect] // must follow stable const rules since it is exposed to stable
            #[lang = stringify!($lang)]
            //# 168
            pub const fn $lang() -> ! {
                // Use Arguments::new_const instead of format_args!("{expr}") to potentially
                // reduce size overhead. The format_args! macro uses str's Display trait to
                // write expr, which calls Formatter::pad, which must accommodate string
                // truncation and padding (even though none is used here). Using
                // Arguments::new_const may allow the compiler to omit Formatter::pad from the
                // output binary, saving up to a few kilobytes.
                panic_fmt(fmt::Arguments::new_const(&[$message]));
            }
        )+
    }
}

//# 181
// Unfortunately this set of strings is replicated here and in a few places in the compiler in
// slightly different forms. It's not clear if there's a good way to deduplicate without adding
// special cases to the compiler (e.g., a const generic function wouldn't have a single definition
// shared across crates, which is exactly what we want here).
//# 185
pub mod panic_const {
    use super::*;
    panic_const! {
        //# 188
        panic_const_add_overflow = "attempt to add with overflow",  // see macro_rules! add_impl
        panic_const_sub_overflow = "attempt to subtract with overflow",
        panic_const_mul_overflow = "attempt to multiply with overflow",
        panic_const_div_overflow = "attempt to divide with overflow",
        panic_const_rem_overflow = "attempt to calculate the remainder with overflow",
        panic_const_neg_overflow = "attempt to negate with overflow",
        panic_const_shr_overflow = "attempt to shift right with overflow",
        panic_const_shl_overflow = "attempt to shift left with overflow",
        panic_const_div_by_zero = "attempt to divide by zero",
        panic_const_rem_by_zero = "attempt to calculate the remainder with a divisor of zero",
        panic_const_coroutine_resumed = "coroutine resumed after completion",
        panic_const_async_fn_resumed = "`async fn` resumed after completion",
        panic_const_async_gen_fn_resumed = "`async gen fn` resumed after completion",
        panic_const_gen_fn_none = "`gen fn` should just keep returning `None` after completion",
        panic_const_coroutine_resumed_panic = "coroutine resumed after panicking",
        panic_const_async_fn_resumed_panic = "`async fn` resumed after panicking",
        panic_const_async_gen_fn_resumed_panic = "`async gen fn` resumed after panicking",
        panic_const_gen_fn_none_panic = "`gen fn` should just keep returning `None` after panicking",
    }
    // Separated panic constants list for async drop feature
    // (May be joined when the corresponding lang items will be in the bootstrap)
    panic_const! {
        panic_const_coroutine_resumed_drop = "coroutine resumed after async drop",
        panic_const_async_fn_resumed_drop = "`async fn` resumed after async drop",
        panic_const_async_gen_fn_resumed_drop = "`async gen fn` resumed after async drop",
        panic_const_gen_fn_none_drop = "`gen fn` resumed after async drop",
    }
}

//# 217
/// Like `panic`, but without unwinding and track_caller to reduce the impact on codesize on the caller.
/// If you want `#[track_caller]` for nicer errors, call `panic_nounwind_fmt` directly.
#[cfg_attr(not(feature = "panic_immediate_abort"), inline(never), cold)]
#[cfg_attr(feature = "panic_immediate_abort", inline)]
#[lang = "panic_nounwind"] // needed by codegen for non-unwinding panics
#[rustc_nounwind]
#[rustc_const_stable_indirect] // must follow stable const rules since it is exposed to stable
//# Called from both the compiler's codegen backend (via its lang item) and internal non-unwinding
//# panic helpers inside core/src/panicking.rs
//# 224
pub const fn panic_nounwind(expr: &'static str) -> ! {
    panic_nounwind_fmt(fmt::Arguments::new_const(&[expr]), /* force_no_backtrace */ false);
}

//# 228
/// Like `panic_nounwind`, but also inhibits showing a backtrace.
#[cfg_attr(not(feature = "panic_immediate_abort"), inline(never), cold)]
#[cfg_attr(feature = "panic_immediate_abort", inline)]
#[rustc_nounwind]
//# Called exclusively by panic_in_cleanup (also inside core/src/panicking.rs), which rustc
//# invokes when a destructor (Drop::drop) panics while the stack is already unwinding.
//# 232
pub fn panic_nounwind_nobacktrace(expr: &'static str) -> ! {
    panic_nounwind_fmt(fmt::Arguments::new_const(&[expr]), /* force_no_backtrace */ true);
}

//# 236
#[inline]
#[track_caller]
//# in Rust 2018 unreachable_display(&"got {}") (never invokes format_args!!), was not
//# syntax error! "got {}" is just a plain &str expression— so non_fmt_panics inspects
//# unreachable_display's argument for {} and warns you.
//# However Rust 2021 / 2024 (always invokes format_args!) gives hard compile error
//# (1 positional argument in format string, but no arguments were given).
//# so it is the helper for compatibility
#[rustc_diagnostic_item = "unreachable_display"] // needed for `non-fmt-panics` lint
//# 239
pub fn unreachable_display<T: fmt::Display>(x: &T) -> ! {
    panic_fmt(format_args!("internal error: entered unreachable code: {}", *x));
}

//# 243
/// This exists solely for the 2015 edition `panic!` macro to trigger
/// a lint on `panic!(my_str_variable);`.
#[inline]
#[track_caller]
#[rustc_diagnostic_item = "panic_str_2015"]
#[rustc_const_stable_indirect] // must follow stable const rules since it is exposed to stable
//# 249
pub const fn panic_str_2015(expr: &str) -> ! {
    panic_display(&expr);
}

//# 253
#[inline]
#[track_caller]
#[lang = "panic_display"] // needed for const-evaluated panics
#[rustc_do_not_const_check] // hooked by const-eval
#[rustc_const_stable_indirect] // must follow stable const rules since it is exposed to stable
//# 258
pub const fn panic_display<T: fmt::Display>(x: &T) -> ! {
    panic_fmt(format_args!("{}", *x));
}

//# 262
#[cfg_attr(not(feature = "panic_immediate_abort"), inline(never), cold, optimize(size))]
#[cfg_attr(feature = "panic_immediate_abort", inline)]
#[track_caller]
#[lang = "panic_bounds_check"] // needed by codegen for panic on OOB array/slice access
fn panic_bounds_check(index: usize, len: usize) -> ! {
    //# 266
    if cfg!(feature = "panic_immediate_abort") {
        super::intrinsics::abort()
    }

    panic!("index out of bounds: the len is {len} but the index is {index}")
}

//# 274
#[cfg_attr(not(feature = "panic_immediate_abort"), inline(never), cold, optimize(size))]
#[cfg_attr(feature = "panic_immediate_abort", inline)]
#[track_caller]
#[lang = "panic_misaligned_pointer_dereference"] // needed by codegen for panic on misaligned pointer deref
#[rustc_nounwind] // `CheckAlignment` MIR pass requires this function to never unwind
//# 279
fn panic_misaligned_pointer_dereference(required: usize, found: usize) -> ! {
    if cfg!(feature = "panic_immediate_abort") {
        super::intrinsics::abort()
    }

    panic_nounwind_fmt(
        format_args!(
            "misaligned pointer dereference: address must be a multiple of {required:#x} but is {found:#x}"
        ),
        /* force_no_backtrace */ false,
    )
}

//# 192
#[cfg_attr(not(feature = "panic_immediate_abort"), inline(never), cold, optimize(size))]
#[cfg_attr(feature = "panic_immediate_abort", inline)]
#[track_caller]
#[lang = "panic_null_pointer_dereference"] // needed by codegen for panic on null pointer deref
#[rustc_nounwind] // `CheckNull` MIR pass requires this function to never unwind
//# 297
fn panic_null_pointer_dereference() -> ! {
    if cfg!(feature = "panic_immediate_abort") {
        super::intrinsics::abort()
    }

    panic_nounwind_fmt(
        format_args!("null pointer dereference occurred"),
        /* force_no_backtrace */ false,
    )
}

//# 308
#[cfg_attr(not(feature = "panic_immediate_abort"), inline(never), cold, optimize(size))]
#[cfg_attr(feature = "panic_immediate_abort", inline)]
#[track_caller]
#[lang = "panic_invalid_enum_construction"] // needed by codegen for panic on invalid enum construction.
#[rustc_nounwind] // `CheckEnums` MIR pass requires this function to never unwind
//# 313
fn panic_invalid_enum_construction(source: u128) -> ! {
    if cfg!(feature = "panic_immediate_abort") {
        super::intrinsics::abort()
    }

    panic_nounwind_fmt(
        format_args!("trying to construct an enum from an invalid value {source:#x}"),
        /* force_no_backtrace */ false,
    )
}

//# 324
/// Panics because we cannot unwind out of a function.
///
/// This is a separate function to avoid the codesize impact of each crate containing the string to
/// pass to `panic_nounwind`.
///
/// This function is called directly by the codegen backend, and must not have
/// any extra arguments (including those synthesized by track_caller).
#[cfg_attr(not(feature = "panic_immediate_abort"), inline(never), cold, optimize(size))]
#[cfg_attr(feature = "panic_immediate_abort", inline)]
#[lang = "panic_cannot_unwind"] // needed by codegen for panic in nounwind function
#[rustc_nounwind]
//# 335
fn panic_cannot_unwind() -> ! {
    // Keep the text in sync with `UnwindTerminateReason::as_str` in `rustc_middle`.
    panic_nounwind("panic in a function that cannot unwind")
}

//# 340
/// Panics because we are unwinding out of a destructor during cleanup.
///
/// This is a separate function to avoid the codesize impact of each crate containing the string to
/// pass to `panic_nounwind`.
///
/// This function is called directly by the codegen backend, and must not have
/// any extra arguments (including those synthesized by track_caller).
#[cfg_attr(not(feature = "panic_immediate_abort"), inline(never), cold, optimize(size))]
#[cfg_attr(feature = "panic_immediate_abort", inline)]
#[lang = "panic_in_cleanup"] // needed by codegen for panic in nounwind function
#[rustc_nounwind]
//# 351
fn panic_in_cleanup() -> ! {
    // Keep the text in sync with `UnwindTerminateReason::as_str` in `rustc_middle`.
    panic_nounwind_nobacktrace("panic in a destructor during cleanup")
}
