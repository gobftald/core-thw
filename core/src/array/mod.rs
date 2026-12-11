//! Utilities for the array primitive type.
//!
//! *[See also the array primitive type](array).*

//# 5
#![stable(feature = "core_array", since = "1.35.0")]

//# 11
use crate::fmt;

//# 16
use crate::ops::{Index, IndexMut};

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

//# 378
#[stable(feature = "index_trait_on_arrays", since = "1.50.0")]
#[rustc_const_unstable(feature = "const_index", issue = "143775")]
//# 380
impl<T, I, const N: usize> const Index<I> for [T; N]
where
    [T]: [const] Index<I>,
{
    type Output = <[T] as Index<I>>::Output;

    #[inline]
    fn index(&self, index: I) -> &Self::Output {
        Index::index(self as &[T], index)
    }
}

//# 392
#[stable(feature = "index_trait_on_arrays", since = "1.50.0")]
#[rustc_const_unstable(feature = "const_index", issue = "143775")]
//# 394
impl<T, I, const N: usize> const IndexMut<I> for [T; N]
where
    [T]: [const] IndexMut<I>,
{
    #[inline]
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        IndexMut::index_mut(self as &mut [T], index)
    }
}
