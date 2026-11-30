//! Ways to create a `str` from bytes slice.

use crate::mem;


//# 146
/// Converts a slice of bytes to a string slice without checking
/// that the string contains valid UTF-8.
///
/// This is an alias to [`str::from_utf8_unchecked`].
///
/// See the safe version, [`from_utf8`], for more information.
///
/// # Safety
///
/// The bytes passed in must be valid UTF-8.
///
/// # Examples
///
/// Basic usage:
///
/// ```
/// use std::str;
///
/// // some bytes, in a vector
/// let sparkle_heart = vec![240, 159, 146, 150];
///
/// let sparkle_heart = unsafe {
///     str::from_utf8_unchecked(&sparkle_heart)
/// };
///
/// assert_eq!("💖", sparkle_heart);
/// ```
#[inline]
#[must_use]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_stable(feature = "const_str_from_utf8_unchecked", since = "1.55.0")]
#[rustc_diagnostic_item = "str_from_utf8_unchecked"]
//# 178
pub const unsafe fn from_utf8_unchecked(v: &[u8]) -> &str {
    // SAFETY: the caller must guarantee that the bytes `v` are valid UTF-8.
    // Also relies on `&str` and `&[u8]` having the same layout.
    unsafe { mem::transmute(v) }
}

//# Why these two implementations (above and next) differ historically:
//# 
//# from_utf8_unchecked was made const fn back in Rust 1.55 (when mem::transmute on shared
//# references &[u8] -> &str was already allowed in const).
//#
//# from_utf8_unchecked_mut was made const fn later (Rust 1.83), when &mut references in
//# const fn were stabilized using raw pointer casts (&mut *(v as *mut [u8] as *mut str))
//# as the idiomatic, borrow-checker-friendly pattern in core.
//#
//# &mut *(v as *mut [u8] as *mut str) is actually better than transmute:
//# - Preserves lifetime & provenance: Casting v as *mut [u8] as *mut str and reborrowing
//# &mut *... ties the output &mut str lifetime directly to v's 'a lifetime and preserves
//# pointer provenance cleanly under Miri / Stacked Borrows.
//# - Works for both & and &mut: In fact, from_utf8_unchecked could equally be written 
//# unsafe { &*(v as *const [u8] as *const str) } — the transmute in from_utf8_unchecked
//# simply remained untouched because it already worked.

//# 184
/// Converts a slice of bytes to a string slice without checking
/// that the string contains valid UTF-8; mutable version.
///
/// This is an alias to [`str::from_utf8_unchecked_mut`].
///
/// See the immutable version, [`from_utf8_unchecked()`] for documentation and safety requirements.
///
/// # Examples
///
/// Basic usage:
///
/// ```
/// use std::str;
///
/// let mut heart = vec![240, 159, 146, 150];
/// let heart = unsafe { str::from_utf8_unchecked_mut(&mut heart) };
///
/// assert_eq!("💖", heart);
/// ```
#[inline]
#[must_use]
#[stable(feature = "str_mut_extras", since = "1.20.0")]
#[rustc_const_stable(feature = "const_str_from_utf8_unchecked_mut", since = "1.83.0")]
#[rustc_diagnostic_item = "str_from_utf8_unchecked_mut"]
//# 208
pub const unsafe fn from_utf8_unchecked_mut(v: &mut [u8]) -> &mut str {
    // SAFETY: the caller must guarantee that the bytes `v`
    // are valid UTF-8, thus the cast to `*mut str` is safe.
    // Also, the pointer dereference is safe because that pointer
    // comes from a reference which is guaranteed to be valid for writes.
    unsafe { &mut *(v as *mut [u8] as *mut str) }
}
