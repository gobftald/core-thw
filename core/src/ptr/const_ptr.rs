use super::*;
use crate::cmp::Ordering::{Equal, Greater, Less};

//# 7
impl<T: PointeeSized> *const T {
    //# 43
    /// Casts to a pointer of another type.
    #[stable(feature = "ptr_cast", since = "1.38.0")]
    #[rustc_const_stable(feature = "const_ptr_cast", since = "1.38.0")]
    #[rustc_diagnostic_item = "const_ptr_cast"]
    #[inline(always)]
    pub const fn cast<U>(self) -> *const U {
        self as _
    }

    //# 149
    #[doc = include_str!("./docs/addr.md")]
    #[must_use]
    #[inline(always)]
    #[stable(feature = "strict_provenance", since = "1.84.0")]
    //# 153
    pub fn addr(self) -> usize {
        // A pointer-to-integer transmute currently has exactly the right semantics: it returns the
        // address without exposing the provenance. Note that this is *not* a stable guarantee about
        // transmute semantics, it relies on sysroot crates having special status.
        // SAFETY: Pointer-to-integer transmutes are valid (if you are okay with losing the
        // provenance).
        //# impl<T: PointeeSized> *const T allows T to be an unsized type ([u8], str, or dyn Trait),
        //# so self might be a 2-word fat pointer (data_ptr, metadata) (8 bytes on 32-bit RISC-V)
        //# rather than a 1-word usize (4 bytes)—and self.cast::<()>() strips away the fat-pointer
        //# metadata (len or vtable), turning *const T into a 1-word thin pointer *const () whose
        //# size always matches usize!
        unsafe { mem::transmute(self.cast::<()>()) }
    }
}

//# 1403
impl<T> *const [T] {
    //# 1404
    /// Returns the length of a raw slice.
    ///
    /// The returned value is the number of **elements**, not the number of bytes.
    ///
    /// This function is safe, even when the raw slice cannot be cast to a slice
    /// reference because the pointer is null or unaligned.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use std::ptr;
    ///
    /// let slice: *const [i8] = ptr::slice_from_raw_parts(ptr::null(), 3);
    /// assert_eq!(slice.len(), 3);
    /// ```
    #[inline]
    #[stable(feature = "slice_ptr_len", since = "1.79.0")]
    #[rustc_const_stable(feature = "const_slice_ptr_len", since = "1.79.0")]
    //$ 1422
    pub const fn len(self) -> usize {
        metadata(self)
    }
}

//# 1567
/// Pointer equality is by address, as produced by the [`<*const T>::addr`](pointer::addr) method.
#[stable(feature = "rust1", since = "1.0.0")]
//# 1569
impl<T: PointeeSized> PartialEq for *const T {
    //# 1570
    #[inline]
    #[allow(ambiguous_wide_pointer_comparisons)]
    //# 1572
    fn eq(&self, other: &*const T) -> bool {
        *self == *other
    }
}

//# 1577
/// Pointer equality is an equivalence relation.
#[stable(feature = "rust1", since = "1.0.0")]
//# 1579
impl<T: PointeeSized> Eq for *const T {}

//# 1581
/// Pointer comparison is by address, as produced by the `[`<*const T>::addr`](pointer::addr)` method.
#[stable(feature = "rust1", since = "1.0.0")]
//# 1583
impl<T: PointeeSized> Ord for *const T {
    #[inline]
    #[allow(ambiguous_wide_pointer_comparisons)]
    //# 1586
    fn cmp(&self, other: &*const T) -> Ordering {
        if self < other {
            Less
        } else if self == other {
            Equal
        } else {
            Greater
        }
    }
}

//# 1597
/// Pointer comparison is by address, as produced by the `[`<*const T>::addr`](pointer::addr)` method.
#[stable(feature = "rust1", since = "1.0.0")]
//# 1599
impl<T: PointeeSized> PartialOrd for *const T {
    //# 1600
    #[inline]
    #[allow(ambiguous_wide_pointer_comparisons)]
    //# 1602
    fn partial_cmp(&self, other: &*const T) -> Option<Ordering> {
        Some(self.cmp(other))
    }

    //# 1606
    #[inline]
    #[allow(ambiguous_wide_pointer_comparisons)]
    //# 1608
    fn lt(&self, other: &*const T) -> bool {
        *self < *other
    }

    //# 1612
    #[inline]
    #[allow(ambiguous_wide_pointer_comparisons)]

    //# 1614
    fn le(&self, other: &*const T) -> bool {
        *self <= *other
    }

    //# 1618
    #[inline]
    #[allow(ambiguous_wide_pointer_comparisons)]
    //# 1620
    fn gt(&self, other: &*const T) -> bool {
        *self > *other
    }

    //# 1624
    #[inline]
    #[allow(ambiguous_wide_pointer_comparisons)]
    //# 1626
    fn ge(&self, other: &*const T) -> bool {
        *self >= *other
    }
}
