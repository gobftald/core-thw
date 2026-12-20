#![allow(missing_debug_implementations)]
#![unstable(feature = "fmt_internals", reason = "internal to format_args!", issue = "none")]

//# 4
//! All types and methods in this file are used by the compiler in
//! the expansion/lowering of format_args!().
//!
//! Do not modify them without understanding the consequences for the format_args!() macro.

//# 9
use super::*;
use crate::hint::unreachable_unchecked;
use crate::ptr::NonNull;

//# 13
#[lang = "format_placeholder"]
#[derive(Copy, Clone)]
//# 15
pub struct Placeholder {
    pub position: usize,
    pub flags: u32,
    pub precision: Count,
    pub width: Count,
}

//# 24
#[lang = "format_count"]
#[derive(Copy, Clone)]
//# 26
pub enum Count {
    /// Specified with a literal number, stores the value
    Is(u16),
    /// Specified using `$` and `*` syntaxes, stores the index into `args`
    Param(usize),
    /// Not specified
    Implied,
}

//# 35
#[derive(Copy, Clone)]
//# 36
//# using in ufmt module
//#enum ArgumentType<'a> {
pub(super) enum ArgumentType<'a> {
    Placeholder {
        // INVARIANT: `formatter` has type `fn(&T, _) -> _` for some `T`, and `value`
        // was derived from a `&'a T`.
        value: NonNull<()>,
        formatter: unsafe fn(NonNull<()>, &mut Formatter<'_>) -> Result,
        _lifetime: PhantomData<&'a ()>,

        //# Why NonNull<()> beats &'a (), *const () and &'a dyn Display
        //# - &'a dyn Display (trait object)
        //#     - 16 bytes per argument (data pointer + vtable pointer) AND forces every
        //#     Display / Debug / Pointer impl to emit a separate vtable in .rodata even
        //#     when unused.
        //#     - NonNull<()>: 8 bytes total (NonNull<()> = 4 bytes + 1 fn pointer = 4 bytes
        //#     on riscv32), zero vtable bloat!
        //# - &'a () (unit reference)
        //#     - Undefined Behavior under Stacked Borrows / Miri: &'a () tells LLVM/Miri
        //#     the borrow covers 0 bytes (size_of::<()>() == 0), so reading a u32 (4 bytes)
        //#     through a transmuted &() violates pointer provenance!
        //#     - NonNull<()> is a raw pointer wrapper (*mut ()), which preserves full memory
        //#     provenance for the underlying T (u32, Option<T>, etc.) without claiming a
        //#     0-byte borrow!
        //# - *const () (raw pointer)
        //#     - Works for provenance, but loses Rust's #[rustc_nonnull_optimization_guaranteed]
        //#     niche optimization (so Option<Argument<'a>> would take 12 bytes instead of 8 bytes).
        //#     - NonNull<()> guarantees non-null niche optimization AND covariance over 'a!
        //#
        //# How NonNull<()> + fn(NonNull<()>, &mut Formatter<'_>) Executes
        //# - When Argument::new_display(&x) runs (where x: &u32), NonNull::from(x).cast()
        //# stores x's 32-bit address in value, and formatter stores the raw code address of
        //# <u32 as Display>::fmt.
        //# - When core::fmt::write later calls (self.formatter)(self.value, f), RISC-V passes
        //# self.value in register a0 and f in register a1—matching the exact ABI of
        //# <u32 as Display>::fmt(&self, f) with zero overhead!
        //#in aother words:
        //# () performs type erasure so ArgumentType<'a> is a single non-generic type
        //# that can store different types (u32, Option<i32>, &str) in one homogeneous
        //# &[Argument<'a>] array, and NonNull guarantees the pointer is never null so
        //# rustc can apply niche optimization to fit the entire ArgumentType<'a> enum
        //# into just 2 machine words (8 bytes on riscv32) with zero extra discriminant
        //# tag!
    },

    //# We do NOT need Count(u16) for runtime execution in our custom ufmt — it is only
    //# kept in enum ArgumentType<'a> (plus Argument::from_usize) as a tiny compile-time
    //# stub so that rustc's built-in format_args! macro never fails to resolve
    //# Argument::from_usize if you ever write {:1$} or {:.*}, and keeping it costs
    //# literally 0 bytes of RISC-V flash!
    #[allow(dead_code)]
    Count(u16),
}

//# 47
/// This struct represents a generic "argument" which is taken by format_args!().
///
#[lang = "format_argument"]
#[derive(Copy, Clone)]
//# 59
pub struct Argument<'a> {
    //# using in ufmt module
    //ty: ArgumentType<'a>,
    pub(super) ty: ArgumentType<'a>,
}

//# 63
macro_rules! argument_new {
    ($t:ty, $x:expr, $f:expr) => {
Argument {
            // INVARIANT: this creates an `ArgumentType<'a>` from a `&'a T` and
            // a `fn(&T, ...)`, so the invariant is maintained.
            ty: ArgumentType::Placeholder {
                value: NonNull::<$t>::from_ref($x).cast(),
                // The Rust ABI considers all pointers to be equivalent, so transmuting a fn(&T) to
                // fn(NonNull<()>) and calling it with a NonNull<()> that points at a T is allowed.
                // However, the CFI sanitizer does not allow this, and triggers a crash when it
                // happens.
                //
                // To avoid this crash, we use a helper function when CFI is enabled. To avoid the
                // cost of this helper function (mainly code-size) when it is not needed, we
                // transmute the function pointer otherwise.
                //
                // This is similar to what the Rust compiler does internally with vtables when KCFI
                // is enabled, where it generates trampoline functions that only serve to adjust the
                // expected type of the argument. `ArgumentType::Placeholder` is a bit like a
                // manually constructed trait object, so it is not surprising that the same approach
                // has to be applied here as well.
                //
                // It is still considered problematic (from the Rust side) that CFI rejects entirely
                // legal Rust programs, so we do not consider anything done here a stable guarantee,
                // but meanwhile we carry this work-around to keep Rust compatible with CFI and
                // KCFI.
                //#
                //# #[cfg(sanitize = "cfi")] and #[cfg(sanitize = "kcfi")] come from rustc's built-in
                //#  -Z sanitizer=cfi (Control Flow Integrity) and -Z sanitizer=kcfi (Kernel Control
                //# Flow Integrity, used by the Linux kernel in Rust) compiler flags—and rustc
                //# automatically sets cfg(sanitize = "...") whenever -Z sanitizer=... is passed on
                //# the command line!
                //# if -Z sanitizer=cfi or -Z sanitizer=kcfi Hardware/LLVM CFI checks the exact static
                //# type hash of indirect function calls (jalr) at runtime; calling a fn(&u32, ...)
                //# pointer through a fn(NonNull<()>, ...) signature triggers a CFI trap! Generating a
                //# per-type trampoline closure `.
                //#
                //# riscv32 does not involved, so this is our branch
                #[cfg(not(any(sanitize = "cfi", sanitize = "kcfi")))]
                formatter: {
                    let f: fn(&$t, &mut Formatter<'_>) -> Result = $f;
                    // SAFETY: This is only called with `value`, which has the right type.
                    //#
                    //# After type earising we 'erase its formatter', it will become a compiled
                    //# function with its pointer which will called with the type erased pointer
                    //# of () but that function happily consume/run since it does not know that
                    //# it is the original value of type.
                    unsafe { core::mem::transmute(f) }
                },
                #[cfg(any(sanitize = "cfi", sanitize = "kcfi"))]
                formatter: |ptr: NonNull<()>, fmt: &mut Formatter<'_>| {
                    let func = $f;
                    // SAFETY: This is the same type as the `value` field.
                    let r = unsafe { ptr.cast::<$t>().as_ref() };
                    (func)(r, fmt)
                },
                _lifetime: PhantomData,
            },
        }
    };
}

//# For implementation of 'fn new_...' in my ufmt module
pub(super) use argument_new;

//# 108
impl Argument<'_> {
    #[inline]
    //# 110
    pub const fn new_display<T: Display>(x: &T) -> Argument<'_> {
        argument_new!(T, x, <T as Display>::fmt)
    }
    #[inline]
    //# 114
    pub const fn new_debug<T: Debug>(x: &T) -> Argument<'_> {
        argument_new!(T, x, <T as Debug>::fmt)
    }

    //# these are implemented in ufmt submodule
    /*
    #[inline]
    //# 122
    pub const fn new_octal<T: Octal>(x: &T) -> Argument<'_> {
        argument_new!(T, x, <T as Octal>::fmt)
    }
    #[inline]
    //# 126
    pub const fn new_lower_hex<T: LowerHex>(x: &T) -> Argument<'_> {
        argument_new!(T, x, <T as LowerHex>::fmt)
    }
    #[inline]
    //# 130
    pub const fn new_upper_hex<T: UpperHex>(x: &T) -> Argument<'_> {
        argument_new!(T, x, <T as UpperHex>::fmt)
    }
    */

    #[inline]
    //# 134
    pub const fn new_pointer<T: Pointer>(x: &T) -> Argument<'_> {
        argument_new!(T, x, <T as Pointer>::fmt)
    }

    //# this is implemented in ufmt submodule
    /*
    #[inline]
    //# 138
    pub const fn new_binary<T: Binary>(x: &T) -> Argument<'_> {
        argument_new!(T, x, <T as Binary>::fmt)
    }
    */

    /*
    #[inline]
    //# 142
    pub const fn new_lower_exp<T: LowerExp>(x: &T) -> Argument<'_> {
        argument_new!(T, x, <T as LowerExp>::fmt)
    }
    #[inline]
    //# 146
    pub const fn new_upper_exp<T: UpperExp>(x: &T) -> Argument<'_> {
        argument_new!(T, x, <T as UpperExp>::fmt)
    }
    */

    //# 158
    /// Format this placeholder argument.
    ///
    /// # Safety
    ///
    /// This argument must actually be a placeholder argument.
    #[inline]
    //# 164
    pub(super) unsafe fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self.ty {
            // SAFETY:
            // Because of the invariant that if `formatter` had the type
            // `fn(&T, _) -> _` then `value` has type `&'b T` where `'b` is
            // the lifetime of the `ArgumentType`, and because references
            // and `NonNull` are ABI-compatible, this is completely equivalent
            // to calling the original function passed to `new` with the
            // original reference, which is sound.
            ArgumentType::Placeholder { formatter, value, .. } => unsafe { formatter(value, f) },
            // SAFETY: the caller promised this.
            ArgumentType::Count(_) => unsafe { unreachable_unchecked() },
                //# How format_args! Separates Placeholder vs. Count Arguments
                //# 1 Two distinct uses of Argument<'_> inside Arguments<'_>:
                //#     - Printable values (ArgumentType::Placeholder): Created via
                //#     Argument::new_display(&x), Argument::new_debug(&x), etc., for {} / {:?}
                //#     placeholders. These hold (value, formatter_fn) and are formatted by
                //#     calling arg.fmt(f).
                //#     - Dynamic width/precision counts (ArgumentType::Count(u16)): Created via
                //#     Argument::from_usize(&width) only when a format string uses dynamic
                //#     width/precision like format_args!("{:1$}", val, width).
                //# 2 How core::fmt::write consumes args: &[Argument<'_>]:
                //#     - For each format placeholder (Placeholder), core::fmt::write first extracts
                //#     any dynamic width or precision arguments by calling arg.as_u16() (which
                //#     matches ArgumentType::Count(n) => Some(n)).
                //#     - Only afterward does core::fmt::write call arg.fmt(f) on the value argument —
                //#     which the format_args! compiler macro guarantees was constructed via
                //#     Argument::new_* (ArgumentType::Placeholder), never Argument::from_usize 
                //#     (ArgumentType::Count).
                //# 3 Why unreachable_unchecked() is used instead of panic!:
                //#     - In core::fmt, avoiding a panic branch inside Argument::fmt prevents pulling
                //#     panic formatting code into every format_args! call site and eliminates a dead
                //#     branch in release builds (while in debug builds with debug_assertions,
                //#     unreachable_unchecked() turns into a trap/abort instruction if that invariant
                //#     were ever violated).
        }
    }
}

//# 188
/// Used by the format_args!() macro to create a fmt::Arguments object.
#[doc(hidden)]
#[unstable(feature = "fmt_internals", issue = "none")]
#[rustc_diagnostic_item = "FmtArgumentsNew"]
//# 192
impl<'a> Arguments<'a> {
    #[inline]
    //# 194
    pub const fn new_const<const N: usize>(pieces: &'a [&'static str; N]) -> Self {
        const { assert!(N <= 1) };
        Arguments { pieces, fmt: None, args: &[] }
    }

    //# 199
    /// When using the format_args!() macro, this function is used to generate the
    /// Arguments structure.
    ///
    /// This function should _not_ be const, to make sure we don't accept
    /// format_args!() and panic!() with arguments in const, even when not evaluated:
    ///
    /// ```compile_fail,E0015
    /// const _: () = if false { panic!("a {}", "a") };
    /// ```
    #[inline]
    //# 209
    pub fn new_v1<const P: usize, const A: usize>(
        pieces: &'a [&'static str; P],
        args: &'a [rt::Argument<'a>; A],
    ) -> Arguments<'a> {
        const { assert!(P >= A && P <= A + 1, "invalid args") }
        Arguments { pieces, fmt: None, args }
    }

    //# 217
    /// Specifies nonstandard formatting parameters.
    ///
    /// SAFETY: the following invariants must be held:
    /// 1. The `pieces` slice must be at least as long as `fmt`.
    /// 2. Every `rt::Placeholder::position` value within `fmt` must be a valid index of `args`.
    /// 3. Every `rt::Count::Param` within `fmt` must contain a valid index of `args`.
    ///
    /// This function should _not_ be const, to make sure we don't accept
    /// format_args!() and panic!() with arguments in const, even when not evaluated:
    ///
    /// ```compile_fail,E0015
    /// const _: () = if false { panic!("a {:1}", "a") };
    /// ```
    #[inline]
    //# 231
    pub unsafe fn new_v1_formatted(
        pieces: &'a [&'static str],
        args: &'a [rt::Argument<'a>],
        fmt: &'a [rt::Placeholder],
    ) -> Arguments<'a> {
        Arguments { pieces, fmt: Some(fmt), args }
    }
}
