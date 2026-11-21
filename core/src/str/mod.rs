//! String manipulation.
//!
//! For more details, see the [`std::str`] module.
//!
//! [`std::str`]: ../../std/str/index.html

//# 7
#![stable(feature = "rust1", since = "1.0.0")]

//# 21
use crate::mem;

//# 118
impl str {
    //# 472
    /// Converts a string slice to a byte slice. To convert the byte slice back
    /// into a string slice, use the [`from_utf8`] function.
    ///
    /// # Examples
    ///
    /// ```
    /// let bytes = "bors".as_bytes();
    /// assert_eq!(b"bors", bytes);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "str_as_bytes", since = "1.39.0")]
    #[must_use]
    #[inline(always)]
    //# When building rustc from source, core is compiled twice: first by the
    //# previous compiler release (stage0), and then by the newly built compiler
    //# (stage1).
    //# If stage1 introduces a new lint or attribute (like #[allow(unnecessary_transmutes)]
    //# or a new #[rustc_*] attribute), stage0 doesn't recognize that attribute or thinks
    //# it is unused/no-op—so core wraps it in #[allow(unused_attributes)] to keep bootstrap
    //# builds warning-free.
    #[allow(unused_attributes)]
    //# 486
    pub const fn as_bytes(&self) -> &[u8] {
        // SAFETY: const sound because we transmute two types with the same layout
        unsafe { mem::transmute(self) }
    }
}