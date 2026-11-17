//! Utilities for comparing and ordering values.
//!

//# 26
#![stable(feature = "rust1", since = "1.0.0")]

//# 32
use crate::marker::PointeeSized;

//# 35
/// Trait for comparisons using the equality operator.
///
/// Implementing this trait for types provides the `==` and `!=` operators for
/// those types.
///
/// `x.eq(y)` can also be written `x == y`, and `x.ne(y)` can be written `x != y`.
/// We use the easier-to-read infix notation in the remainder of this documentation.
///
/// This trait allows for comparisons using the equality operator, for types
/// that do not have a full equivalence relation. For example, in floating point
/// numbers `NaN != NaN`, so floating point types implement `PartialEq` but not
/// [`trait@Eq`]. Formally speaking, when `Rhs == Self`, this trait corresponds
/// to a [partial equivalence relation].
///
/// [partial equivalence relation]: https://en.wikipedia.org/wiki/Partial_equivalence_relation
//# PartialEq defines partial equality (symmetry and transitivity, allowing cases
//# where a value is not equal to itself, such as NaN != NaN), whereas Eq is an empty
//# marker subtrait (pub trait Eq: PartialEq) guaranteeing full equivalence (adding
//# reflexivity: a == a is always true).
//#
//# Rust separates them beause under IEEE 754 floating-point math, NaN == NaN must
//# evaluate to false. Because f32 and f64 violate a == a, they can implement PartialEq
//# (so == and != operators work), but cannot implement Eq.
//#
//# Data structures like HashMap<K, V> and BTreeMap<K, V> require keys to satisfy K: Eq.
//# If f32 were allowed as a HashMap key, inserting a NaN key would make it impossible
//# to look up or remove later because NaN != NaN would never match itself.
//#
//# f32::NAN is a special 32-bit floating-point constant representing "Not a Number" under
//# the IEEE 754 standard, produced when a floating-point operation has no well-defined
//# numeric result (such as 0.0 / 0.0 or (-1.0_f32).sqrt())
//#
//# EEE 754 Bit Representation: In 32-bit floating-point format (1 sign bit, 8 exponent bits,
//# 23 mantissa/fraction bits), a NaN is encoded by setting all 8 exponent bits to 1 (0xFF)
//# and any non-zero value in the 23 mantissa bits. In Rust's core, f32::NAN is specifically
//# defined as a quiet NaN with the bit pattern 0x7fc0_0000 (f32::from_bits(0x7fc0_0000)).
//#
//# Under IEEE 754 rules, any ordered comparison (==, <, <=, >, >=) involving NaN evaluates
//# to false, and != evaluates to true—so f32::NAN == f32::NAN is false (which is why f32
//# implements PartialEq but not Eq).
///
/// Implementations must ensure that `eq` and `ne` are consistent with each other:
///
/// - `a != b` if and only if `!(a == b)`.
///
/// The default implementation of `ne` provides this consistency and is almost
/// always sufficient. It should not be overridden without very good reason.
///
/// If [`PartialOrd`] or [`Ord`] are also implemented for `Self` and `Rhs`, their methods must also
/// be consistent with `PartialEq` (see the documentation of those traits for the exact
/// requirements). It's easy to accidentally make them disagree by deriving some of the traits and
/// manually implementing others.
///
/// The equality relation `==` must satisfy the following conditions
/// (for all `a`, `b`, `c` of type `A`, `B`, `C`):
///
/// - **Symmetry**: if `A: PartialEq<B>` and `B: PartialEq<A>`, then **`a == b`
///   implies `b == a`**; and
///
/// - **Transitivity**: if `A: PartialEq<B>` and `B: PartialEq<C>` and `A:
///   PartialEq<C>`, then **`a == b` and `b == c` implies `a == c`**.
///   This must also work for longer chains, such as when `A: PartialEq<B>`, `B: PartialEq<C>`,
///   `C: PartialEq<D>`, and `A: PartialEq<D>` all exist.
///
/// Note that the `B: PartialEq<A>` (symmetric) and `A: PartialEq<C>`
/// (transitive) impls are not forced to exist, but these requirements apply
/// whenever they do exist.
///
/// Violating these requirements is a logic error. The behavior resulting from a logic error is not
/// specified, but users of the trait must ensure that such logic errors do *not* result in
/// undefined behavior. This means that `unsafe` code **must not** rely on the correctness of these
/// methods.
#[lang = "eq"]
#[stable(feature = "rust1", since = "1.0.0")]
#[doc(alias = "==")]
#[doc(alias = "!=")]
#[rustc_on_unimplemented(
    message = "can't compare `{Self}` with `{Rhs}`",
    label = "no implementation for `{Self} == {Rhs}`",
    append_const_msg
)]
#[rustc_diagnostic_item = "PartialEq"]
#[rustc_const_unstable(feature = "const_cmp", issue = "143800")]
//# 251
pub const trait PartialEq<Rhs: PointeeSized = Self>: PointeeSized {
    /// Tests for `self` and `other` values to be equal, and is used by `==`.
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_diagnostic_item = "cmp_partialeq_eq"]
    fn eq(&self, other: &Rhs) -> bool;

    /// Tests for `!=`. The default implementation is almost always sufficient,
    /// and should not be overridden without very good reason.
    #[inline]
    #[must_use]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_diagnostic_item = "cmp_partialeq_ne"]
    fn ne(&self, other: &Rhs) -> bool {
        !self.eq(other)
    }
}

//# 269
/// Derive macro generating an impl of the trait [`PartialEq`].
/// The behavior of this macro is described in detail [here](PartialEq#derivable).
#[rustc_builtin_macro]
#[stable(feature = "builtin_macro_prelude", since = "1.38.0")]
#[allow_internal_unstable(core_intrinsics, structural_match)]
//# 274
pub macro PartialEq($item:item) {
    /* compiler built-in */
}

//# 278
/// Trait for comparisons corresponding to [equivalence relations](
/// https://en.wikipedia.org/wiki/Equivalence_relation).
///
/// The primary difference to [`PartialEq`] is the additional requirement for reflexivity. A type
/// that implements [`PartialEq`] guarantees that for all `a`, `b` and `c`:
///
/// - symmetric: `a == b` implies `b == a` and `a != b` implies `!(a == b)`
/// - transitive: `a == b` and `b == c` implies `a == c`
///
/// `Eq`, which builds on top of [`PartialEq`] also implies:
///
/// - reflexive: `a == a`
///
/// This property cannot be checked by the compiler, and therefore `Eq` is a trait without methods.
///
/// Violating this property is a logic error. The behavior resulting from a logic error is not
/// specified, but users of the trait must ensure that such logic errors do *not* result in
/// undefined behavior. This means that `unsafe` code **must not** rely on the correctness of these
/// methods.
///
/// Floating point types such as [`f32`] and [`f64`] implement only [`PartialEq`] but *not* `Eq`
/// because `NaN` != `NaN`.
///
/// ## Derivable
///
/// This trait can be used with `#[derive]`. When `derive`d, because `Eq` has no extra methods, it
/// is only informing the compiler that this is an equivalence relation rather than a partial
/// equivalence relation. Note that the `derive` strategy requires all fields are `Eq`, which isn't
/// always desired.
///
/// ## How can I implement `Eq`?
///
/// If you cannot use the `derive` strategy, specify that your type implements `Eq`, which has no
/// extra methods:
///
/// ```
/// enum BookFormat {
///     Paperback,
///     Hardback,
///     Ebook,
/// }
///
/// struct Book {
///     isbn: i32,
///     format: BookFormat,
/// }
///
/// impl PartialEq for Book {
///     fn eq(&self, other: &Self) -> bool {
///         self.isbn == other.isbn
///     }
/// }
///
/// impl Eq for Book {}
/// ```
#[doc(alias = "==")]
#[doc(alias = "!=")]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "Eq"]
#[const_trait]
#[rustc_const_unstable(feature = "const_cmp", issue = "143800")]
//# 339
pub trait Eq: [const] PartialEq<Self> + PointeeSized {
    // this method is used solely by `impl Eq or #[derive(Eq)]` to assert that every component of a
    // type implements `Eq` itself. The current deriving infrastructure means doing this assertion
    // without using a method on this trait is nearly impossible.
    //
    // This should never be implemented by hand.
    #[doc(hidden)]
    //# In core, small, heavily inlined functions like PartialEq::ne (!self.eq(other)) or
    //# panic/formatting helpers are monomorphized and inlined thousands of times across a
    //# user's binary. Without #[coverage(off)], LLVM would generate thousands of redundant
    //# 64-bit global counters and filename tables just for != checks—bloating binary size
    //# and slowing down execution.
    //#
    //# When a user runs a test suite with coverage enabled, they want to know which lines
    //# of their own code were never tested. Putting #[coverage(off)] on PartialEq::ne and
    //# internal helpers tells rustc not to emit any coverage counters or line mappings for
    //# them, keeping coverage reports focused on the user's code and keeping instrumented
    //# binaries fast and small.
    #[coverage(off)]
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    fn assert_receiver_is_total_eq(&self) {}
}

//# 352
/// Derive macro generating an impl of the trait [`Eq`].
#[rustc_builtin_macro]
#[stable(feature = "builtin_macro_prelude", since = "1.38.0")]
#[allow_internal_unstable(core_intrinsics, derive_eq, structural_match)]
#[allow_internal_unstable(coverage_attribute)]
//# 357
pub macro Eq($item:item) {
    /* compiler built-in */
}

//# 361
// FIXME: this struct is used solely by #[derive] to
// assert that every component of a type implements Eq.
//
// This struct should never appear in user code.
#[doc(hidden)]
//# Suppresses the missing_debug_implementations compiler lint on a public type that
//# does not implement core::fmt::Debug.
//#
//# Crate-Wide Lint: core/src/lib.rs enables #![warn(missing_debug_implementations)]
//# at the top of the crate so every public struct or enum in core remembers to implement
//# Debug. Internal structs like AssertParamIsEq<T>, AssertParamIsCopy<T>, and
//# AssertParamIsClone<T> are marked pub only so #[derive(...)] macro expansions can
//# reference them from user crates, so they add #[allow(missing_debug_implementations)]
//# to avoid implementing Debug unnecessarily.
#[allow(missing_debug_implementations)]
#[unstable(feature = "derive_eq", reason = "deriving hack, should not be public", issue = "none")]
//# 368
pub struct AssertParamIsEq<T: Eq + PointeeSized> {
    //# error[E0412]: cannot find type `PhantomData` in module `crate::marker`
    //# for the first time made me to implement pub struct PhantomData<T: PointeeSized>;
    //# as #[lang = "phantom_data"]
    _field: crate::marker::PhantomData<T>,
}