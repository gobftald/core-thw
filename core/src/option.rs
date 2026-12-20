//! Optional values.
//!
//! Type [`Option`] represents an optional value: every [`Option`]
//! is either [`Some`] and contains a value, or [`None`], and
//! does not. [`Option`] types are very common in Rust code, as
//! they have a number of uses:
//!
//! * Initial values
//! * Return values for functions that are not defined
//#
//# A partial function is a function that produces a valid output for some inputs
//# in its input type, but has no valid answer (is undefined) for other inputs—such
//# as dividing by zero (10 / 0), looking up a key that isn't in a map, or calling
//# .next() on an exhausted iterator.
//# As a contrast: total function is defined for every single possible input in its
//# domain; always produces a valid output.
//#
//!   over their entire input range (partial functions)
//! * Return value for otherwise reporting simple errors, where [`None`] is
//!   returned on error
//! * Optional struct fields
//! * Struct fields that can be loaned or "taken"
//! * Optional function arguments
//! * Nullable pointers
//! * Swapping things out of difficult situations
//!
//! [`Option`]s are commonly paired with pattern matching to query the presence
//! of a value and take action, always accounting for the [`None`] case.
//!
//! ```
//! fn divide(numerator: f64, denominator: f64) -> Option<f64> {
//!     if denominator == 0.0 {
//!         None
//!     } else {
//!         Some(numerator / denominator)
//!     }
//! }
//!
//! // The return value of the function is an option
//! let result = divide(2.0, 3.0);
//!
//! // Pattern match to retrieve the value
//! match result {
//!     // The division was valid
//!     Some(x) => println!("Result: {x}"),
//!     // The division was invalid
//!     None    => println!("Cannot divide by 0"),
//! }
//! ```
//!

//# 577
#![stable(feature = "rust1", since = "1.0.0")]

//# 580
use crate::marker::Destruct;

//# 581
use crate::ops::{self, ControlFlow};
use crate::panicking::panic;

//# 584
use crate::convert;

//# 586
/// The `Option` type. See [the module level documentation](self) for more.
//# Tell the documentation search engine to look inside wrapper types like Option<T>
//# or Result<T, E> when matching function signatures.
//#
//# Improves Type Search: When a user searches rustdoc by type signature (for example,
//# searching -> u32), #[doc(search_unbox)] allows the search index to match functions 
//# that return Option<u32> or Result<u32, Error> as if u32 were unboxed.
#[doc(search_unbox)]
//# Hash derive macro needs discriminant_value, a compiler intrinsic that inspects the
//# physical memory layout of any enum at runtime and returns its logical variant tag as
//# a standard integer.
//#
//# Because Rust optimizes enum layouts aggressively to save memory, you cannot just read
//# the first byte of an enum to find out which variant it holds. discriminant_value bridges
//# the gap between how an enum is physically packed in RAM and its logical variant index.
//#
//# When an enum like Option<T> does not specify a #[repr(...)] attribute, rustc sets its
//# DiscriminantKind::Discriminant associated type to isize by default.
//# So #[derive(Hash)] injects let discr = core::intrinsics::discriminant_value(self) — which
//# evaluates to an isize — and immediately calls Hash::hash(&discr, state). Without
//# impl Hash for isize, rustc doesn't know how to feed that enum tag into the Hasher.
#[derive(Copy, Debug, Hash)]
#[derive_const(Eq)]
#[rustc_diagnostic_item = "Option"]
#[lang = "Option"]
#[stable(feature = "rust1", since = "1.0.0")]
//# Suppresses a Clippy linter warning that fires when a type uses #[derive(Hash)] alongside a
//# manual impl PartialEq instead of #[derive(PartialEq)].
//#
//# Hash-Equality Contract (k1 == k2 implies hash(k1) == hash(k2)): Rust requires that two equal
//# values produce the exact same hash. When a type derives Hash automatically (which hashes every
//# field) while implementing PartialEq manually (which might ignore or normalize certain fields),
//# Clippy warns (clippy::derived_hash_with_manual_eq) because the manual equality logic could
//# accidentally violate the hash contract.
//#
//# Types in core (such as Option<T> or Result<T, E>) derive Hash while implementing PartialEq
//# manually to attach #[rustc_const_unstable] / const PartialEq attributes or custom ne optimizations.
//# Because the manual PartialEq still compares the exact same fields as #[derive(Hash)], core adds
//# #[allow(clippy::derived_hash_with_manual_eq)] to silence the false positive.
#[allow(clippy::derived_hash_with_manual_eq)] // PartialEq is manually implemented equivalently
//# 594
pub enum Option<T> {
    /// No value.
    #[lang = "None"]
    #[stable(feature = "rust1", since = "1.0.0")]
    None,
    /// Some value of type `T`.
    #[lang = "Some"]
    #[stable(feature = "rust1", since = "1.0.0")]
    //# I got error[E0412]: cannot find type `AssertParamIsEq` in module `$crate::cmp`
    //# When #[derive(Eq)] expands on Option<T>, rustc generates a hidden helper struct
    //# core::cmp::AssertParamIsEq<T> to enforce that every field type (T) implements Eq
    //# — so you must define AssertParamIsEq inside core/src/cmp.rs.
    //#
    //# When someone derives Eq on e.g. Option<f32> (where f32 does not implement Eq),
    //# #[derive(Eq)] emits struct _AssertEq where T: Eq using core::cmp::AssertParamIsEq<T>.
    //#
    //# This is the same Pattern as Copy and Clone: Just as #[derive(Copy)] and #[derive(Clone)]
    //# expand to AssertParamIsCopy<T> and AssertParamIsClone<T>, #[derive(Eq)] expands to
    //# core::cmp::AssertParamIsEq<T>.
    Some(#[stable(feature = "rust1", since = "1.0.0")] T),
}

//# 605
/////////////////////////////////////////////////////////////////////////////
// Type implementation
/////////////////////////////////////////////////////////////////////////////

//# 609
impl<T> Option<T> {
    //# 610
    /////////////////////////////////////////////////////////////////////////
    // Querying the contained values
    /////////////////////////////////////////////////////////////////////////

    //# 614
    /// Returns `true` if the option is a [`Some`] value.
    ///
    /// # Examples
    ///
    /// ```
    /// let x: Option<u32> = Some(2);
    /// assert_eq!(x.is_some(), true);
    ///
    /// let x: Option<u32> = None;
    /// assert_eq!(x.is_some(), false);
    /// ```
    #[must_use = "if you intended to assert that this has a value, consider `.unwrap()` instead"]
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_stable(feature = "const_option_basics", since = "1.48.0")]
    //# 629
    pub const fn is_some(&self) -> bool {
        matches!(*self, Some(_))
    }

    //# 633
    /// Returns `true` if the option is a [`Some`] and the value inside of it matches a predicate.
    ///
    /// # Examples
    ///
    /// ```
    /// let x: Option<u32> = Some(2);
    /// assert_eq!(x.is_some_and(|x| x > 1), true);
    ///
    /// let x: Option<u32> = Some(0);
    /// assert_eq!(x.is_some_and(|x| x > 1), false);
    ///
    /// let x: Option<u32> = None;
    /// assert_eq!(x.is_some_and(|x| x > 1), false);
    ///
    /// let x: Option<String> = Some("ownership".to_string());
    /// assert_eq!(x.as_ref().is_some_and(|x| x.len() > 1), true);
    /// println!("still alive {:?}", x);
    /// ```
    #[must_use]
    #[inline]
    #[stable(feature = "is_some_and", since = "1.70.0")]
    #[rustc_const_unstable(feature = "const_option_ops", issue = "143956")]
    //#
    //# self triggers: 'destructor of `Option<T>` cannot be evaluated at compile-time'
    //# '#![feature(const_precise_live_drops)]' was needed in lib.rs.
    //# 655
    pub const fn is_some_and(self, f: impl [const] FnOnce(T) -> bool + [const] Destruct) -> bool {
        match self {
            None => false,
            Some(x) => f(x),
        }
    }

    //# 918
    /// Returns the contained [`Some`] value, consuming the `self` value.
    ///
    /// # Panics
    ///
    /// Panics if the value is a [`None`] with a custom panic message provided by
    /// `msg`.
    ///
    /// # Examples
    ///
    /// ```
    /// let x = Some("value");
    /// assert_eq!(x.expect("fruits are healthy"), "value");
    /// ```
    ///
    /// ```should_panic
    /// let x: Option<&str> = None;
    /// x.expect("fruits are healthy"); // panics with `fruits are healthy`
    /// ```
    ///
    /// # Recommended Message Style
    ///
    /// We recommend that `expect` messages are used to describe the reason you
    /// _expect_ the `Option` should be `Some`.
    ///
    /// ```should_panic
    /// # let slice: &[u8] = &[];
    /// let item = slice.get(0)
    ///     .expect("slice should not be empty");
    /// ```
    ///
    /// **Hint**: If you're having trouble remembering how to phrase expect
    /// error messages remember to focus on the word "should" as in "env
    /// variable should be set by blah" or "the given binary should be available
    /// and executable by the current user".
    ///
    /// For more detail on expect message styles and the reasoning behind our
    /// recommendation please refer to the section on ["Common Message
    /// Styles"](../../std/error/index.html#common-message-styles) in the [`std::error`](../../std/error/index.html) module docs.
    #[inline]
    #[track_caller]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_diagnostic_item = "option_expect"]
    #[rustc_allow_const_fn_unstable(const_precise_live_drops)]
    #[rustc_const_stable(feature = "const_option", since = "1.83.0")]
    //# 962
    //pub const fn expect(self, msg: &str) -> T {
    pub const fn expect(self, msg: &'static str) -> T {
        match self {
            Some(val) => val,
            None => expect_failed(msg),
        }
    }

    //# 1014
    /// Returns the contained [`Some`] value or a provided default.
    ///
    /// Arguments passed to `unwrap_or` are eagerly evaluated; if you are passing
    /// the result of a function call, it is recommended to use [`unwrap_or_else`],
    /// which is lazily evaluated.
    ///
    /// [`unwrap_or_else`]: Option::unwrap_or_else
    ///
    /// # Examples
    ///
    /// ```
    /// assert_eq!(Some("car").unwrap_or("bike"), "car");
    /// assert_eq!(None.unwrap_or("bike"), "bike");
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    //# It is an internal compiler attribute that lets a #[stable] const fn use an unstable
    //# const feature internally without exposing that unstable requirement to callers.
    //#
    //# Normally, a #[stable] const fn can only call other stable const operations so that
    //# stable Rust users never accidentally depend on incomplete const evaluation rules. 
    //# However, core authors often need to use unstable const capabilities inside a function
    //# whose public API is already stable.
    //#
    //# Adding #[rustc_allow_const_fn_unstable(...)] tells rustc to bypass that stability check
    //# inside the function body while keeping the function callable in stable const contexts.
    //#
    //# What const_precise_live_drops Does Specifically
    //# - Default Conservative Check (Without const_precise_live_drops): By default, rustc's
    //# const evaluator forbids dropping non-Copy generic values (T) inside a const fn, even on
    //# code paths where the value was already moved out.
    //#     - rustc looks at all local variables and parameters of type T (where T is generic 
    //#     and not bounded by T: Copy).
    //#     - Because T might implement Drop, the basic checker sees a local binding of type T 
    //#     (like self or default or an intermediate variable let x = val;) and conservatively 
    //#     says: "This function has a non-Copy generic binding T that reaches a scope exit / drop
    //#     point—rejected in const fn."
	//#     - It does not trace every branch of a match or if to prove whether the value was moved
    //#     out along every single branch.
    //# - Flow-Sensitive Check (With const_precise_live_drops):
    //#     - const_precise_live_drops turns on precise liveness analysis (the same move/initialization
    //#     tracking used for runtime MIR drop elaboration).
    //#     - Instead of rejecting the whole function just because a generic T binding exists, rustc
    //#     traces each branch individually:
    //#         - If x: T was moved out before the end of the branch, rustc proves its drop flag is 
    //#         "uninitialized/moved" and allows it.
    //#         - It only rejects the const fn if a generic T actually remains live and unmoved at a
    //#         drop point (such as default in unwrap_or when T actually has a custom Drop impl).
    //#         It is why 'T: [const] Destruct,', meaning T must have a const destructor such as
    //#         T: Copy or a const impl Drop—before unwrap_or can be called in a const context.
    //# Requires #![feature(rustc_attrs)]
    #[rustc_allow_const_fn_unstable(const_precise_live_drops)]
    #[rustc_const_unstable(feature = "const_option_ops", issue = "143956")]
    // 1032
    pub const fn unwrap_or(self, default: T) -> T
    //# both self and default complain about '#![feature(const_destruct)]'
    //# default: T case is trivial, see 'T: [const] Destruct,' below
    //# but self (Option<T>) is not so trivial:
    //# - In Option::Some(val) => val: You destructured self and moved its inner field val (T).
    //# The outer self (Option<T>) variable still sits in its stack slot and reaches the end of the
    //# function scope }
    //# - In Option::None => default: self was never moved at all—it still holds the Option::None
    //# value until the closing brace }, where self goes out of scope and is dropped.
    //#
    //# Without #![feature(const_destruct)] rustc does not activate the [const] Destruct effect goal
    //# solver during const-safety checking—so it ignores the where Self: [const] Destruct bound 
    where
        //# '#![feature(const_trait_impl)]' is needed for [const]
        //# Normally in Rust, trait methods (like Clone::clone, PartialEq::eq, or Drop::drop) cannot
        //# be called inside a const fn or const block because the compiler doesn't know if a generic
        //# T's implementation can run at compile time.
        //#
        //# '#![feature(const_trait_impl)]' solves this by introducing const trait bounds and const
        //# implementations:
        //# - pub const trait Clone (or const impl Clone for u32): Marks a trait and its implementations
        //# as safe to execute during compile-time const evaluation.
        //# - T: [const] Destruct or T: [const] Clone: Allows a const fn to call trait methods (or run
        //# destructors) on a generic type T when evaluated at compile time, while still working normally
        //# at runtime for non-const types.
        //#
        //# This also requires the Freeze auto trait (#[lang = "freeze"]) in core::marker whenever it
        //# evaluates const destructors ([const] Destruct) or interior mutability checks during const
        //# evaluation.
        //#
        //# When rustc checks whether dropping default: T inside a const fn (T: [const] Destruct) is safe
        //# at compile time, it verifies whether T contains any interior mutability (UnsafeCell) that could
        //# be mutated during destruction. To make that determination, the compiler looks up the freeze lang
        //# item (#[lang = "freeze"]).
        //# Since const values are strictly immutable and can be placed directly into read-only memory
        //# segments like .rodata. So any attempt to write to an UnsafeCell inside it at runtime causes an
        //# immediate hardware memory protection fault / crash.
        //#
        //# Because Freeze is an auto trait, rustc automatically implements it for all types that don't
        //# contain UnsafeCell — you do not need to write any impl Freeze blocks manually.
        T: [const] Destruct,
    {
        match self {
            //# Some and None comes from prelude
            Some(x) => x,
            None => default,
        }

        //# Rustc also requires the Copy lang item (#[lang = "copy"]) because your
        //# const fn unwrap_or (with T: [const] Destruct and Freeze) triggers the compiler's internal 
        //# s_copy / trivial-drop check during const evaluation.
        //# See comments above for '#[rustc_allow_const_fn_unstable(const_precise_live_drops)]'
    }
//# 2028
}

//# 2172
// This is a separate function to reduce the code size of .expect() itself.
#[cfg_attr(not(feature = "panic_immediate_abort"), inline(never))]
#[cfg_attr(feature = "panic_immediate_abort", inline)]
#[cold]
#[track_caller]
//# 2177
//const fn expect_failed(msg: &str) -> ! {
const fn expect_failed(msg: &'static str) -> ! {
    //panic_display(&msg)
    panic(msg)
}

//# 2181
///////////////////////////////////////////////////////////////////////////
// Trait implementations
/////////////////////////////////////////////////////////////////////////////

//# 2185
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_clone", issue = "142757")]
//# 2187
impl<T> const Clone for Option<T>
where
    // FIXME(const_hack): the T: [const] Destruct should be inferred from the Self: [const] Destruct in clone_from.
    // See https://github.com/rust-lang/rust/issues/144207
    T: [const] Clone + [const] Destruct,
{
    #[inline]
    fn clone(&self) -> Self {
        match self {
            Some(x) => Some(x.clone()),
            None => None,
        }
    }

    #[inline]
    fn clone_from(&mut self, source: &Self) {
        match (self, source) {
            (Some(to), Some(from)) => to.clone_from(from),
            (to, from) => *to = from.clone(),
        }
    }
}

//# 2342
// Ideally, LLVM should be able to optimize our derive code to this.
// Once https://github.com/llvm/llvm-project/issues/52622 is fixed, we can
// go back to deriving `PartialEq`.
#[stable(feature = "rust1", since = "1.0.0")]
impl<T> crate::marker::StructuralPartialEq for Option<T> {}

//# 2348
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_cmp", issue = "143800")]
//# 2349
impl<T: [const] PartialEq> const PartialEq for Option<T> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        // Spelling out the cases explicitly optimizes better than
        // `_ => false`
        match (self, other) {
            (Some(l), Some(r)) => *l == *r,
            (Some(_), None) => false,
            (None, Some(_)) => false,
            (None, None) => true,
        }
    }
}

//# 2642
#[unstable(feature = "try_trait_v2", issue = "84277", old_name = "try_trait")]
#[rustc_const_unstable(feature = "const_try", issue = "74935")]
//# 2644
impl<T> const ops::Try for Option<T> {
    type Output = T;
    type Residual = Option<convert::Infallible>;

    #[inline]
    //# 2649
    fn from_output(output: Self::Output) -> Self {
        Some(output)
    }

    #[inline]
    //# 2654
    fn branch(self) -> ControlFlow<Self::Residual, Self::Output> {
        match self {
            Some(v) => ControlFlow::Continue(v),
            None => ControlFlow::Break(None),
        }
    }
}

//# 2662
#[unstable(feature = "try_trait_v2", issue = "84277", old_name = "try_trait")]
#[rustc_const_unstable(feature = "const_try", issue = "74935")]
// Note: manually specifying the residual type instead of using the default to work around
// https://github.com/rust-lang/rust/issues/99940
impl<T> const ops::FromResidual<Option<convert::Infallible>> for Option<T> {
    #[inline]
    //# 2668
    fn from_residual(residual: Option<convert::Infallible>) -> Self {
        match residual {
            //# convert::Infallible is an empty enum
            None => None,
        }
    }
}

//# 2685
#[unstable(feature = "try_trait_v2_residual", issue = "91285")]
#[rustc_const_unstable(feature = "const_try", issue = "74935")]
//# 2687
impl<T> const ops::Residual<T> for Option<convert::Infallible> {
    type TryType = Option<T>;
}
