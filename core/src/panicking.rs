//! Panic support for core

//# 25
#![unstable(
    feature = "panic_internals",
    reason = "internal details of the implementation of the `panic!` and related macros",
    issue = "none"
)]

//# 31
use crate::fmt;

//# 33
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
#[rustc_do_not_const_check] // hooked by const-eval
//# Permits stable const fns (such as Ord::clamp or Option::unwrap) to call
//# panic_fmt indirectly via assert!/panic!, while keeping direct calls to
//# core::panicking::panic_fmt gated behind #[unstable(feature = "panic_internals")].
#[rustc_const_stable_indirect] // must follow stable const rules since it is exposed to stable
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

//# 125
/// The underlying implementation of core's `panic!` macro when no formatting is used.
// Never inline unless panic_immediate_abort to avoid code
// bloat at the call sites as much as possible.
#[cfg_attr(not(feature = "panic_immediate_abort"), inline(never), cold)]
#[cfg_attr(feature = "panic_immediate_abort", inline)]
#[track_caller]
#[rustc_const_stable_indirect] // must follow stable const rules since it is exposed to stable
#[lang = "panic"] // used by lints and miri for panics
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
