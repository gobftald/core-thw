//! The `Clone` trait for types that cannot be 'implicitly copied'.
//!
//! In Rust, some simple types are "implicitly copyable" and when you
//! assign them or pass them as arguments, the receiver will get a copy,
//! leaving the original value in place. These types do not require
//! allocation to copy and do not have finalizers (i.e., they do not
//! contain owned boxes or implement [`Drop`]), so the compiler considers
//! them cheap and safe to copy. For other types copies must be made
//! explicitly, by convention implementing the [`Clone`] trait and calling
//! the [`clone`] method.
//!
//! [`clone`]: Clone::clone
//!
//! Basic usage example:
//!
//! ```
//! let s = String::new(); // String type implements Clone
//! let copy = s.clone(); // so we can clone it
//! ```
//!
//! To easily implement the Clone trait, you can also use
//! `#[derive(Clone)]`. Example:
//!
//! ```
//! #[derive(Clone)] // we add the Clone trait to Morpheus struct
//! struct Morpheus {
//!    blue_pill: f32,
//!    red_pill: i64,
//! }
//!
//! fn main() {
//!    let f = Morpheus { blue_pill: 0.0, red_pill: 0 };
//!    let copy = f.clone(); // and now we can clone it!
//! }
//! ```

//# 37
#![stable(feature = "rust1", since = "1.0.0")]

//# 39
use crate::marker::{Destruct, PointeeSized};

//# 43
/// A common trait that allows explicit creation of a duplicate value.
//# triggered by Copy trait
#[stable(feature = "rust1", since = "1.0.0")]
#[lang = "clone"]
#[rustc_diagnostic_item = "Clone"]
//# Internal compiler attribute that tells rustc's dead-code analyzer (dead_code lint)
//# to ignore field reads inside a marked trait or method so unused struct fields still
//# trigger "field is never read" warnings.
//#
//# Normally, when any method reads self.my_field, rustc marks my_field as "used" and
//# suppresses the dead_code warning. However, automatic #[derive(...)] macros generate
//# boilerplate code that reads every field on a struct even if the user never uses that
//# field anywhere else in their program. This attribute prevents False Suppression of
//# dead_code Warnings
#[rustc_trivial_field_reads]
#[rustc_const_unstable(feature = "const_clone", issue = "142757")]
//# 194
pub const trait Clone: Sized {
    //# 195
    /// Returns a duplicate of the value.
    ///
    /// Note that what "duplicate" means varies by type:
    /// - For most types, this creates a deep, independent copy
    /// - For reference types like `&T`, this creates another reference to the same value
    /// - For smart pointers like [`Arc`] or [`Rc`], this increments the reference count
    ///   but still points to the same underlying data
    ///
    /// [`Arc`]: ../../std/sync/struct.Arc.html
    /// [`Rc`]: ../../std/rc/struct.Rc.html
    ///
    /// # Examples
    ///
    /// ```
    /// # #![allow(noop_method_call)]
    /// let hello = "Hello"; // &str implements Clone
    ///
    /// assert_eq!("Hello", hello.clone());
    /// ```
    ///
    /// Example with a reference-counted type:
    ///
    /// ```
    /// use std::sync::{Arc, Mutex};
    ///
    /// let data = Arc::new(Mutex::new(vec![1, 2, 3]));
    /// let data_clone = data.clone(); // Creates another Arc pointing to the same Mutex
    ///
    /// {
    ///     let mut lock = data.lock().unwrap();
    ///     lock.push(4);
    /// }
    ///
    /// // Changes are visible through the clone because they share the same underlying data
    /// assert_eq!(*data_clone.lock().unwrap(), vec![1, 2, 3, 4]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use = "cloning is often expensive and is not expected to have side effects"]
    // Clone::clone is special because the compiler generates MIR to implement it for some types.
    // See InstanceKind::CloneShim.
    #[lang = "clone_fn"]
    //# 236
    fn clone(&self) -> Self;

    //# 238
    /// Performs copy-assignment from `source`.
    ///
    /// `a.clone_from(&b)` is equivalent to `a = b.clone()` in functionality,
    /// but can be overridden to reuse the resources of `a` to avoid unnecessary
    /// allocations.
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    //# 245
    fn clone_from(&mut self, source: &Self)
    where
        //# At this development stage there is only one other '[const] Destruct'
        //# in 'fn unwrap_or' in option module. And that also requires the Freeze
        //# auto trait (#[lang = "freeze"]). See comments there.
        Self: [const] Destruct,
    {
        *self = source.clone() 
        //# self complains about '#![feature(const_destruct)]'
        //# since the previous value stored inside *self (self: &mut Self) gets overwritten
        // when *self = ... executes.
        //# Without #![feature(const_destruct)] rustc does not activate the [const] Destruct effect goal
        //# solver during const-safety checking—so it ignores the where Self: [const] Destruct bound
    }

    //# These two methods triggered first 'requires `legacy_receiver lang_item' error
}

//# 253
/// Derive macro generating an impl of the trait `Clone`.
#[rustc_builtin_macro]
#[stable(feature = "builtin_macro_prelude", since = "1.38.0")]
#[allow_internal_unstable(core_intrinsics, derive_clone_copy)]
//# 257
pub macro Clone($item:item) {
    /* compiler built-in */
}

//# 314
// FIXME(aburka): these structs are used solely by #[derive] to
// assert that every component of a type implements Clone or Copy.
//
// These structs should never appear in user code.
#[doc(hidden)]
//# Suppresses rustc's missing_debug_implementations lint — a crate-wide policy
//# lint enabled in factory core (#![warn(missing_debug_implementations)]) that
//# warns whenever a pub struct, enum, or union does not implement core::fmt::Debug.
#[allow(missing_debug_implementations)]
#[unstable(
    feature = "derive_clone_copy",
    reason = "deriving hack, should not be public",
    issue = "none"
)]
//# 325
pub struct AssertParamIsClone<T: Clone + PointeeSized> {
    _field: crate::marker::PhantomData<T>,
}
//# 328
#[doc(hidden)]
#[allow(missing_debug_implementations)]
#[unstable(
    feature = "derive_clone_copy",
    reason = "deriving hack, should not be public",
    issue = "none"
)]
//# 225
pub struct AssertParamIsCopy<T: Copy + PointeeSized> {
    _field: crate::marker::PhantomData<T>,
}


//# 566
/// Implementations of `Clone` for primitive types.
///
/// Implementations that cannot be described in Rust
/// are implemented in `traits::SelectionContext::copy_clone_conditions()`
/// in `rustc_trait_selection`.
//# 571
mod impls {
    use crate::marker::PointeeSized;

    //# 574
    macro_rules! impl_clone {
        ($($t:ty)*) => {
            $(
                #[stable(feature = "rust1", since = "1.0.0")]
                //# 578
                impl Clone for $t {
                    #[inline(always)]
                    fn clone(&self) -> Self {
                        *self
                    }
                }
            )*
        }
    }

    //# 588
    impl_clone! {
        usize u8 u16 u32 u64 u128
        isize i8 i16 i32 i64 i128
        f16 f32 f64 f128
        bool char
    }

    //# (the never type) exists so generic types containing ! — such as Result<T, !>
    //# or Option<!>—can implement Clone and Copy.
    //#
    //# In September 2025 (when actual compiler was built), ! was already allowed in 
    //# unction return positions (fn foo() -> !), but using ! as a standalone type in
    //# trait implementations (impl Clone for !), struct fields, or generic type arguments
    //# (Result<u32, !>) was still gated behind #![feature(never_type)].
    #[unstable(feature = "never_type", issue = "35121")]
    //# 596
    impl Clone for ! {
        #[inline]
        fn clone(&self) -> Self {
            *self
        }
    }

    #[stable(feature = "rust1", since = "1.0.0")]
    //# 604
    impl<T: PointeeSized> Clone for *const T {
        #[inline(always)]
        fn clone(&self) -> Self {
            *self
        }
    }

    #[stable(feature = "rust1", since = "1.0.0")]
    //# 612
    impl<T: PointeeSized> Clone for *mut T {
        #[inline(always)]
        fn clone(&self) -> Self {
            *self
        }
    }

    /// Shared references can be cloned, but mutable references *cannot*!
    #[stable(feature = "rust1", since = "1.0.0")]
    //# 621
    impl<T: PointeeSized> Clone for &T {
        #[inline(always)]
        #[rustc_diagnostic_item = "noop_method_clone"]
        fn clone(&self) -> Self {
            self
        }
    }

    /// Shared references can be cloned, but mutable references *cannot*!
    #[stable(feature = "rust1", since = "1.0.0")]
    //#
    //# I is a negative trait implementation that explicitly forbids cloning mutable
    //# references (&mut T), preserving Rust's core guarantee that only one exclusive
    //# &mut T can exist at a time.
    
    //# 631
    impl<T: PointeeSized> !Clone for &mut T {}
}
