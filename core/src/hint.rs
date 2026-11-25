#![stable(feature = "core_hint", since = "1.27.0")]

//# 3
//! Hints to compiler that affects how code should be emitted or optimized.
//!
//! Hints may be compile time or runtime.

//# 8
use crate::intrinsics;

#[inline]
#[stable(feature = "unreachable", since = "1.27.0")]
#[rustc_const_stable(feature = "const_unreachable_unchecked", since = "1.57.0")]
#[track_caller]
//# 102
pub const unsafe fn unreachable_unchecked() -> ! {
    /*
    ub_checks::assert_unsafe_precondition!(
        check_language_ub,
        "hint::unreachable_unchecked must never be reached",
        () => false
    );
    */

    // SAFETY: the safety contract for `intrinsics::unreachable` must
    // be upheld by the caller.
    unsafe { intrinsics::unreachable() }
}
