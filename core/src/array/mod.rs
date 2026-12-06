//! Utilities for the array primitive type.
//!
//! *[See also the array primitive type](array).*

//# 5
#![stable(feature = "core_array", since = "1.35.0")]

//# 11
use crate::fmt;

//# Slices (`[T]`) & Arrays (`[T; N]`) -> `[a, b, c]`)
//# In standard Rust (core::fmt), slices [T], arrays [T; N], tuples (A, B), and Option<T>
//# deliberately implement ONLY Debug (and NOT Display) because there is no single universal
//# "human-readable" way to format a collection—for instance, should [72, 105] print as 
//# "[72, 105]", "Hi" (ASCII/UTF-8), "72 105", or "72\n105"?
#[stable(feature = "rust1", since = "1.0.0")]
//# 352
impl<T: fmt::Debug, const N: usize> fmt::Debug for [T; N] {
    //# 353
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        
        //fmt::Debug::fmt(&&self[..], f)

        //# since #[lang = "RangeFull"] is not implemented yet
        //# we use unsized array-to-slice coercion which needs zero RangeFull lang items
        let slice: &[T] = self;
        fmt::Debug::fmt(slice, f)
    }
}