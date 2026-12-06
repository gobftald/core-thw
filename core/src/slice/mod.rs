//! Slice management and manipulation.
//!
//! For more details see [`std::slice`].
//!
//! [`std::slice`]: ../../std/slice/index.html

//# 7
#![stable(feature = "rust1", since = "1.0.0")]

//# 17
use crate::ptr;

//# 38
pub(crate) mod index;
mod iter;
mod raw;

//# 61
#[stable(feature = "rust1", since = "1.0.0")]
pub use iter::{Iter, IterMut};

//# 75
#[stable(feature = "rust1", since = "1.0.0")]
pub use raw::from_raw_parts;

//# 99
impl<T> [T] {
    //# 100
    /// Returns the number of elements in the slice.
    ///
    /// # Examples
    ///
    /// ```
    /// let a = [1, 2, 3];
    /// assert_eq!(a.len(), 3);
    /// ```
    #[lang = "slice_len_fn"]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_slice_len", since = "1.39.0")]
    #[rustc_no_implicit_autorefs]
    #[inline]
    #[must_use]
    //# 114
    pub const fn len(&self) -> usize {
        ptr::metadata(self)
    }
    //# 1017
    /// assert_eq!(iterator.next(), Some(&4));
    /// assert_eq!(iterator.next(), None);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_unstable(feature = "const_slice_make_iter", issue = "137737")]
    #[inline]
    #[rustc_diagnostic_item = "slice_iter"]
    //# 1036
    pub const fn iter(&self) -> Iter<'_, T> {
        Iter::new(self)
    }

    //# 1040
    /// Returns an iterator that allows modifying each value.
    ///
    /// The iterator yields all items from start to end.
    ///
    /// # Examples
    ///
    /// ```
    /// let x = &mut [1, 2, 4];
    /// for elem in x.iter_mut() {
    ///     *elem += 2;
    /// }
    /// assert_eq!(x, &[3, 4, 6]);
    /// ```
    #[rustc_const_unstable(feature = "const_slice_make_iter", issue = "137737")]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[inline]
    //# 1056
    pub const fn iter_mut(&mut self) -> IterMut<'_, T> {
        IterMut::new(self)
    }
}
