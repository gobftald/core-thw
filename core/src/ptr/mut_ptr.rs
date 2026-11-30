//# 1
use super::*;
use crate::cmp::Ordering::{Equal, Greater, Less};

//# 3
use crate::marker::PointeeSized;

//# 8
impl<T: PointeeSized> *mut T {
    //# 26
    /// Casts to a pointer of another type.
    #[stable(feature = "ptr_cast", since = "1.38.0")]
    #[rustc_const_stable(feature = "const_ptr_cast", since = "1.38.0")]
    #[rustc_diagnostic_item = "ptr_cast"]
    #[inline(always)]
    //# 31
    pub const fn cast<U>(self) -> *mut U {
        self as _
    }

    //# 120
    /// Changes constness without changing the type.
    ///
    /// This is a bit safer than `as` because it wouldn't silently change the type if the code is
    /// refactored.
    ///
    /// While not strictly required (`*mut T` coerces to `*const T`), this is provided for symmetry
    /// with [`cast_mut`] on `*const T` and may have documentation value if used instead of implicit
    /// coercion.
    ///
    /// [`cast_mut`]: pointer::cast_mut
    #[stable(feature = "ptr_const_cast", since = "1.65.0")]
    #[rustc_const_stable(feature = "ptr_const_cast", since = "1.65.0")]
    #[rustc_diagnostic_item = "ptr_cast_const"]
    #[inline(always)]
    //# 134
    pub const fn cast_const(self) -> *const T {
        self as _
    }

    //# 138
    #[doc = include_str!("./docs/addr.md")]
    ///
    /// [without_provenance]: without_provenance_mut
    #[must_use]
    #[inline(always)]
    #[stable(feature = "strict_provenance", since = "1.84.0")]
    //# 144
    pub fn addr(self) -> usize {
        // A pointer-to-integer transmute currently has exactly the right semantics: it returns the
        // address without exposing the provenance. Note that this is *not* a stable guarantee about
        // transmute semantics, it relies on sysroot crates having special status.
        // SAFETY: Pointer-to-integer transmutes are valid (if you are okay with losing the
        // provenance).
        unsafe { mem::transmute(self.cast::<()>()) }
    }

    //# 909
    #[doc = include_str!("./docs/add.md")]
    ///
    /// # Examples
    ///
    /// ```
    /// let mut s: String = "123".to_string();
    /// let ptr: *mut u8 = s.as_mut_ptr();
    ///
    /// unsafe {
    ///     assert_eq!('2', *ptr.add(1) as char);
    ///     assert_eq!('3', *ptr.add(2) as char);
    /// }
    /// ```
    #[stable(feature = "pointer_methods", since = "1.26.0")]
    #[must_use = "returns a new pointer rather than modifying its argument"]
    #[rustc_const_stable(feature = "const_ptr_offset", since = "1.61.0")]
    #[inline(always)]
    #[track_caller]
    //# 927
    pub const unsafe fn add(self, count: usize) -> Self
    where
        T: Sized,
    {

        /*
        #[cfg(debug_assertions)]
        #[inline]
        #[rustc_allow_const_fn_unstable(const_eval_select)]
        //# 934
        const fn runtime_add_nowrap(this: *const (), count: usize, size: usize) -> bool {
            const_eval_select!(
                @capture { this: *const (), count: usize, size: usize } -> bool:
                if const {
                    true
                } else {
                    let Some(byte_offset) = count.checked_mul(size) else {
                        return false;
                    };
                    let (_, overflow) = this.addr().overflowing_add(byte_offset);
                    byte_offset <= (isize::MAX as usize) && !overflow
                }
            )
        }

        #[cfg(debug_assertions)] // Expensive, and doesn't catch much in the wild.
        ub_checks::assert_unsafe_precondition!(
            check_language_ub,
            "ptr::add requires that the address calculation does not overflow",
            (
                this: *const () = self as *const (),
                count: usize = count,
                size: usize = size_of::<T>(),
            ) => runtime_add_nowrap(this, count, size)
        );
        */

        // SAFETY: the caller must uphold the safety contract for `offset`.
        unsafe { intrinsics::offset(self, count) }
    }
}

//# 1668
impl<T> *mut [T] {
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
    /// let slice: *mut [i8] = ptr::slice_from_raw_parts_mut(ptr::null_mut(), 3);
    /// assert_eq!(slice.len(), 3);
    /// ```
    #[inline(always)]
    #[stable(feature = "slice_ptr_len", since = "1.79.0")]
    #[rustc_const_stable(feature = "const_slice_ptr_len", since = "1.79.0")]
    //# 1687
    pub const fn len(self) -> usize {
        metadata(self)
    }
}

//# 1996
/// Pointer equality is by address, as produced by the [`<*mut T>::addr`](pointer::addr) method.
#[stable(feature = "rust1", since = "1.0.0")]
//# 1998
impl<T: PointeeSized> PartialEq for *mut T {
    //# 1999
    #[inline(always)]
    #[allow(ambiguous_wide_pointer_comparisons)]
    //# 2001
    fn eq(&self, other: &*mut T) -> bool {
        *self == *other
    }
}

//# 2006
/// Pointer equality is an equivalence relation.
#[stable(feature = "rust1", since = "1.0.0")]
//# 2208
impl<T: PointeeSized> Eq for *mut T {}

//# 2010
/// Pointer comparison is by address, as produced by the [`<*mut T>::addr`](pointer::addr) method.
#[stable(feature = "rust1", since = "1.0.0")]
//# 2012
impl<T: PointeeSized> Ord for *mut T {
    //# 2013
    #[inline]
    #[allow(ambiguous_wide_pointer_comparisons)]
    //# 2015
    fn cmp(&self, other: &*mut T) -> Ordering {
        if self < other {
            Less
        } else if self == other {
            Equal
        } else {
            Greater
        }
    }
}

//# 2026
/// Pointer comparison is by address, as produced by the [`<*mut T>::addr`](pointer::addr) method.
#[stable(feature = "rust1", since = "1.0.0")]
//# 2028
impl<T: PointeeSized> PartialOrd for *mut T {
    //# 2029
    #[inline(always)]
    #[allow(ambiguous_wide_pointer_comparisons)]
    //# 2031
    fn partial_cmp(&self, other: &*mut T) -> Option<Ordering> {
        Some(self.cmp(other))
    }

    //# 2035
    #[inline(always)]
    #[allow(ambiguous_wide_pointer_comparisons)]
    //# 2037
    fn lt(&self, other: &*mut T) -> bool {
        *self < *other
    }

    //# 2041
    #[inline(always)]
    #[allow(ambiguous_wide_pointer_comparisons)]
    //# 2043
    fn le(&self, other: &*mut T) -> bool {
        *self <= *other
    }

    //# 2047
    #[inline(always)]
    #[allow(ambiguous_wide_pointer_comparisons)]
    //# 2049
    fn gt(&self, other: &*mut T) -> bool {
        *self > *other
    }

    //# 2053
    #[inline(always)]
    #[allow(ambiguous_wide_pointer_comparisons)]
    //# 2055
    fn ge(&self, other: &*mut T) -> bool {
        *self >= *other
    }
}