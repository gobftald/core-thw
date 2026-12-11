//! Primitive traits and types representing basic properties of types.
//!
//! Rust types can be classified in various useful ways according to
//! their intrinsic properties. These classifications are represented
//! as traits.

//# 7
#![stable(feature = "rust1", since = "1.0.0")]

//# 17
use crate::cmp;

//# 18
use crate::fmt::Debug;
use crate::hash::{Hash, Hasher};

//# 22
// NOTE: for consistent error messages between `core` and `minicore`, all `diagnostic` attributes
// should be replicated exactly in `minicore` (if `minicore` defines the item).

/// Implements a given marker trait for multiple types at the same time.
///
/// The basic syntax looks like this:
/// ```ignore private macro
/// marker_impls! { MarkerTrait for u8, i8 }
/// ```
/// You can also implement `unsafe` traits
/// ```ignore private macro
/// marker_impls! { unsafe MarkerTrait for u8, i8 }
/// ```
/// Add attributes to all impls:
/// ```ignore private macro
/// marker_impls! {
///     #[allow(lint)]
///     #[unstable(feature = "marker_trait", issue = "none")]
///     MarkerTrait for u8, i8
/// }
/// ```
/// And use generics:
/// ```ignore private macro
/// marker_impls! {
///     MarkerTrait for
///         u8, i8,
///         {T: ?Sized} *const T,
///         {T: ?Sized} *mut T,
///         {T: MarkerTrait} PhantomData<T>,
///         u32,
/// }
/// ```
#[unstable(feature = "internal_impls_macro", issue = "none")]
// Allow implementations of `UnsizedConstParamTy` even though std cannot use that feature.
//# see explanation there, when it will be implemented
#[allow_internal_unstable(unsized_const_params)]
//# the previous annotation needs #![feature(internal_impls_macro)]
//# 57
macro marker_impls {
    ( $(#[$($meta:tt)*])* $Trait:ident for $({$($bounds:tt)*})? $T:ty $(, $($rest:tt)*)? ) => {
        $(#[$($meta)*])* impl< $($($bounds)*)? > $Trait for $T {}
        marker_impls! { $(#[$($meta)*])* $Trait for $($($rest)*)? }
    },
    ( $(#[$($meta:tt)*])* $Trait:ident for ) => {},

    ( $(#[$($meta:tt)*])* unsafe $Trait:ident for $({$($bounds:tt)*})? $T:ty $(, $($rest:tt)*)? ) => {
        $(#[$($meta)*])* unsafe impl< $($($bounds)*)? > $Trait for $T {}
        marker_impls! { $(#[$($meta)*])* unsafe $Trait for $($($rest)*)? }
    },
    ( $(#[$($meta:tt)*])* unsafe $Trait:ident for ) => {},
}

//# 71
/// Types that can be transferred across thread boundaries.
///
/// This trait is automatically implemented when the compiler determines it's
/// appropriate.
///
/// An example of a non-`Send` type is the reference-counting pointer
/// [`rc::Rc`][`Rc`]. If two threads attempt to clone [`Rc`]s that point to the same
/// reference-counted value, they might try to update the reference count at the
/// same time, which is [undefined behavior][ub] because [`Rc`] doesn't use atomic
/// operations. Its cousin [`sync::Arc`][arc] does use atomic operations (incurring
/// some overhead) and thus is `Send`.
///
/// See [the Nomicon](../../nomicon/send-and-sync.html) and the [`Sync`] trait for more details.
///
/// [`Rc`]: ../../std/rc/struct.Rc.html
/// [arc]: ../../std/sync/struct.Arc.html
/// [ub]: ../../reference/behavior-considered-undefined.html
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "Send"]
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be sent between threads safely",
    label = "`{Self}` cannot be sent between threads safely"
)]
//# 94
pub unsafe auto trait Send {
    // empty.
}

#[stable(feature = "rust1", since = "1.0.0")]
//# 99
//# first it pops 'error[E0658]: negative trait bounds are not fully implemented'
//# so we need to add #![feature(negative_impls)]
impl<T: PointeeSized> !Send for *const T {}
//# 101
#[stable(feature = "rust1", since = "1.0.0")]

impl<T: PointeeSized> !Send for *mut T {}

//# 103
// Most instances arise automatically, but this instance is needed to link up `T: Sync` with
// `&T: Send` (and it also removes the unsound default instance `T Send` -> `&T: Send` that would
// otherwise exist).
//#+//# Send and Sync are auto traits (unsafe auto trait Send {}). By default,
//# the compiler automatically implements Send for a struct or reference if
//# all of its fields/components are Send.
//#
//# Without a manual override, the compiler would generate impl<T: Send> Send
//# for &T. That would be unsound because sending a shared reference &T to
//# another thread lets two threads read T at the same time—which is the exact
//# definition of Sync, not Send.
#[stable(feature = "rust1", since = "1.0.0")]
//# 107
unsafe impl<T: Sync + PointeeSized> Send for &T {}

//# Why Sized, MetaSized and PointeeSized are needed:
//#
//# even the empty 'pub extern "C" fn _start() -> !' in core_test/main gives error:
//# error: requires `sized` lang_item
//#
//# the compiler checks whether the return type of every function (! in _start() -> !)
//# is Sized during ABI and layout calculation.
//# ABI and return-slot check: When rustc lowers a function signature (especially extern "C") to
//# machine code, it inspects the return type (!, the never type) to determine how values are
//# returned in registers or on the stack.
//# Built-in Sized check on return types: As part of computing a type's layout and ABI (layout_of),
//# rustc queries whether the return type implements Sized (#[lang = "sized"]).
//#
//# No fallback in #![no_core]: Even though ! (never) is a built-in primitive type that never returns
//# at runtime, rustc cannot answer the query "is ! Sized?" until the #[lang = "sized"] trait (along
//# with its supertraits MetaSized and PointeeSized) has been defined and loaded into the crate.

//# 109
//# In modern Rust he compiler's type system organizes size guarantees into a three-tier trait hierarchy:
//# PointeeSized, MetaSized, and Sized.
//#
//# 1. The Trait Hierarchy
//# Each trait adds a stricter guarantee about what the compiler knows at compile time:
//# PointeeSized         (Broadest: any valid pointee, even extern types with unknown metadata)
//# ^^^^supertrait
//# MetaSized            (Size & alignment can be computed at runtime from pointer metadata)
//# ^^^^supertrait
//# Sized                (Strictest: exact size & alignment are known statically at compile time)
//#
//# - PointeeSized (#[lang = "pointee_sized"]): The root bound for any type that can sit behind
//# a raw pointer (*const T) or reference (&T). It includes standard types, slices ([T]), trait
//# objects (dyn Trait), and extern type declarations whose size cannot even be determined at runtime.
//# - MetaSized (#[lang = "meta_sized"]): A subtrait of PointeeSized for types whose size and alignment
//# can be calculated from pointer metadata (such as the length of [T] or the vtable of dyn Trait).
//# Every Rust type except extern type implements MetaSized.
//# - Sized (#[lang = "sized"]): A subtrait of MetaSized for types whose exact byte size and alignment
//# are fixed constants at compile time (primitives, structs with sized fields, enums, pointers).
//#
//# 2. Why They Are Necessary in #![no_core]
//# Even if your own code only uses fixed-size integers and enums, rustc requires all three lang items
//# for basic type-checking and implicit bounds:
//# - Implicit Generic Bounds: Whenever you write <T> (like pub enum Option<T>), rustc silently desugars
//# it to <T: Sized>. Without the Sized lang item, no generic type or function can be compiled.
//# - Implicit Trait Bounds (?Sized): Whenever you write trait Foo {} or T: ?Sized, rustc needs MetaSized
//# and PointeeSized as the default upper bounds on Self and type parameters so pointers (*const T, &T)
//# remain legal for unsized types.
//# - Compiler-Synthesized Implementations: Unlike normal traits, Sized, MetaSized, and PointeeSized
//# cannot be manually implemented with impl Sized for u32 {}. Marking them with #[lang = "..."] instructs
//# rustc to automatically synthesize implementations for every qualifying type based on its layout.
//#
//# ?Sized means "may or may not be Sized"—it opts a type parameter out of Rust's automatic Sized
//# requirement. Why it exists?
//#
//# In Rust, every generic type parameter has an implicit Sized bound by default:
//# - Writing fn foo<T>(x: &T) actually means fn foo<T: Sized>(x: &T).
//# - Because of that implicit bound, foo cannot accept dynamically sized types (DSTs) like string slices
//# (str), slices ([u8]), or trait objects (dyn Trait).
//#
//# Key Rules for ?Sized
//# - Must be behind a pointer or reference: Because the compiler does not know the stack size of an
//# unsized type at compile time, a T: ?Sized parameter cannot be passed directly by value
//# (fn foo<T: ?Sized>(x: T) is illegal). It must sit behind indirection like &T, &mut T, *const T,
//# or Box<T>.
//# - Only works with Sized: Rust does not allow ? on arbitrary traits (there is no ?Clone or ?Copy).
//# The ? syntax is a special language rule exclusively for relaxing default bounds like Sized.
//# - Connection to MetaSized / PointeeSized: Under the hood in modern rustc, writing T: ?Sized relaxes
//# the implicit T: Sized bound down to T: MetaSized (so pointers like &T still know how to compute T's
//# size and alignment at runtime).
//#
/// Types with a constant size known at compile time.
///
/// All type parameters have an implicit bound of `Sized`. The special syntax
/// `?Sized` can be used to remove this bound if it's not appropriate.
///
/// ```
/// # #![allow(dead_code)]
/// struct Foo<T>(T);
/// struct Bar<T: ?Sized>(T);
///
/// // struct FooUse(Foo<[i32]>); // error: Sized is not implemented for [i32]
/// struct BarUse(Bar<[i32]>); // OK
/// ```
///
/// The one exception is the implicit `Self` type of a trait. A trait does not
/// have an implicit `Sized` bound as this is incompatible with [trait object]s
/// where, by definition, the trait needs to work with all possible implementors,
/// and thus could be any size.
///
/// Although Rust will let you bind `Sized` to a trait, you won't
/// be able to use it to form a trait object later:
///
/// ```
/// # #![allow(unused_variables)]
/// trait Foo { }
/// trait Bar: Sized { }
///
/// struct Impl;
/// impl Foo for Impl { }
/// impl Bar for Impl { }
///
/// let x: &dyn Foo = &Impl;    // OK
/// // let y: &dyn Bar = &Impl; // error: the trait `Bar` cannot be made into an object
/// ```
///
/// [trait object]: ../../book/ch17-02-trait-objects.html
#[doc(alias = "?", alias = "?Sized")]
#[stable(feature = "rust1", since = "1.0.0")]
#[lang = "sized"]
#[diagnostic::on_unimplemented(
    message = "the size for values of type `{Self}` cannot be known at compilation time",
    label = "doesn't have a size known at compile-time"
)]
//# #[fundamental] tells the Rust compiler's coherence (orphan rule) checker that Sized, MetaSized,
//# and PointeeSized have special, fixed behavior across all crates so downstream crates can safely
//# write generic trait implementations without triggering coherence conflicts.
//#
//# Overriding standard orphan rules: Normally, Rust prevents downstream crates from implementing
//# a foreign trait for a foreign type (or writing blanket impl<T> ForeignTrait for LocalType<T>)
//# if a future version of core might add a conflicting implementation.
//#
//# Negative reasoning guarantee: Marking Sized as #[fundamental] promises the compiler that core
//# will never dynamically add Sized to a type that is currently unsized (?Sized). Because of this
//# guarantee, downstream crates can rely on whether a type implements Sized or not when writing
//# impl blocks.
//#
//# In short, #[fundamental] locks down the coherence rules for Sized, MetaSized, and PointeeSized
//# so any downstream crate (like our core-test binary) can implement traits for its own types cleanly
//# without orphan-rule errors.
#[fundamental]
//# In Rust, overlapping trait implementations are forbidden (error[E0119]: conflicting
//# implementations of trait). If you write impl<T> MyTrait for T, you cannot also write
//# impl<T: Copy> MyTrait for T.
//#
//# Specialization removes that restriction by marking the general implementation's methods with
//# default, allowing a more specific impl to override them.
//#
//# But the two types of specialization (specialisation and min_specialisation) is provided only
//# if this trait was attributed.
//#
//# Rustc erases lifetimes before compiling machine code because lifetimes have zero runtime
//# representation. Dpecializing on a lifetime bound like where T: 'static can cause rustc to
//# pick the wrong impl and trigger undefined behavior.
//#
//# '#[rustc_specialization_trait]' on Sized tells rustc's specialization checker that T: Sized
//# is a purely structural, lifetime-independent property—so specialized impl blocks in core and
//# std can safely specialize on T: Sized vs. T: ?Sized without soundness issues.
//# - Sizedness Never Depends on Lifetimes: Whether a type T has a compile-time known size (T: Sized)
//# is determined completely by its type layout (u32, [u8; 4], structs) and never changes based on
//# lifetime parameters ('a vs. 'static).
//# - Enables T: ?Sized vs. T: Sized Specialization in core/std: Many generic types in core and alloc
//# (like Box<T>, Rc<T>, Arc<T>, Cell<T>, or formatting/pointer traits) write a general blanket
//# implementation for T: ?Sized and a faster or more ergonomic specialized implementation for
//# T: Sized (for example, avoiding fat-pointer metadata handling when T: Sized).
//# - Passes min_specialization Rules: Under #![feature(min_specialization)], a specialized impl is
//# only allowed to add extra trait bounds if those traits are marked #[rustc_specialization_trait]
//# (like Sized. Putting #[rustc_specialization_trait] on Sized in unlocks T: Sized specialization
//# across the rest of core, alloc, and std.
#[rustc_specialization_trait]
//# Internal compiler attribute that forbids anyone (including core itself) from writing manual
//# impl Trait for Type blocks for a trait—forcing all implementations to be synthesized automatically
//# by rustc.
#[rustc_deny_explicit_impl]
//# Prevents Automatic Trait Implementation on dyn Trait: Normally in Rust, whenever a trait is
//# object-safe, rustc automatically generates an internal implementation of MyTrait for dyn MyTrait
//# so trait objects satisfy the trait themselves.
//# This trait blocks dyn Sized / dyn PointeeSized / dyn Destruct even it 'seems' to object safe.
#[rustc_do_not_implement_via_object]
//# Internal compiler attribute that tells rustc's trait solver to treat cycles in trait proof trees
//# as valid (true) rather than rejecting them as infinite recursion.
//# In Rust, most traits are inductive—proving T: Trait cannot depend on T: Trait itself, or rustc
//# stops with an overflow error. However, auto traits and built-in compiler marker traits (Sized,
//# MetaSized, PointeeSized, Destruct, Send, Sync, Freeze, Unpin) are marked #[rustc_coinductive].
#[rustc_coinductive]
//# 160
pub trait Sized: MetaSized {
    // Empty.
}

//#165
/// Types whose size can be determined from pointer metadata.
#[unstable(feature = "sized_hierarchy", issue = "none")]
#[lang = "meta_sized"]
#[diagnostic::on_unimplemented(
    message = "the size for values of type `{Self}` cannot be known",
    label = "doesn't have a known size"
)]
#[fundamental]
#[rustc_specialization_trait]
#[rustc_deny_explicit_impl]
#[rustc_do_not_implement_via_object]
// `MetaSized` being coinductive, despite having supertraits, is okay for the same reasons as
// `Sized` above.
//# see above
#[rustc_coinductive]
//# 177
pub trait MetaSized: PointeeSized {
    // Empty
}

//# 182
/// Types that may or may not have a constant size known at compile time.
#[unstable(feature = "sized_hierarchy", issue = "none")]
#[lang = "pointee_sized"]
#[diagnostic::on_unimplemented(
    message = "values of type `{Self}` may or may not have a size",
    label = "may or may not have a known size"
)]
#[fundamental]
#[rustc_specialization_trait]
#[rustc_deny_explicit_impl]
#[rustc_do_not_implement_via_object]
#[rustc_coinductive]
//# 194
pub trait PointeeSized {
    // Empty
}

//# 198
/// Types that can be "unsized" to a dynamically-sized type.
///
/// For example, the sized array type `[i8; 2]` implements `Unsize<[i8]>` and
/// `Unsize<dyn fmt::Debug>`.
///
/// All implementations of `Unsize` are provided automatically by the compiler.
/// Those implementations are:
///
/// - Arrays `[T; N]` implement `Unsize<[T]>`.
/// - A type implements `Unsize<dyn Trait + 'a>` if all of these conditions are met:
///   - The type implements `Trait`.
///   - `Trait` is dyn-compatible[^1].
///   - The type is sized.
///   - The type outlives `'a`.
/// - Trait objects `dyn TraitA + AutoA... + 'a` implement `Unsize<dyn TraitB + AutoB... + 'b>`
///    if all of these conditions are met:
///   - `TraitB` is a supertrait of `TraitA`.
///   - `AutoB...` is a subset of `AutoA...`.
///   - `'a` outlives `'b`.
/// - Structs `Foo<..., T1, ..., Tn, ...>` implement `Unsize<Foo<..., U1, ..., Un, ...>>`
///   where any number of (type and const) parameters may be changed if all of these conditions
///   are met:
///   - Only the last field of `Foo` has a type involving the parameters `T1`, ..., `Tn`.
///   - All other parameters of the struct are equal.
///   - `Field<T1, ..., Tn>: Unsize<Field<U1, ..., Un>>`, where `Field<...>` stands for the actual
///     type of the struct's last field.
///
/// `Unsize` is used along with [`ops::CoerceUnsized`] to allow
/// "user-defined" containers such as [`Rc`] to contain dynamically-sized
/// types. See the [DST coercion RFC][RFC982] and [the nomicon entry on coercion][nomicon-coerce]
/// for more details.
///
/// [`ops::CoerceUnsized`]: crate::ops::CoerceUnsized
/// [`Rc`]: ../../std/rc/struct.Rc.html
/// [RFC982]: https://github.com/rust-lang/rfcs/blob/master/text/0982-dst-coercion.md
/// [nomicon-coerce]: ../../nomicon/coercions.html
/// [^1]: Formerly known as *object safe*.
#[unstable(feature = "unsize", issue = "18598")]
#[lang = "unsize"]
#[rustc_deny_explicit_impl]
#[rustc_do_not_implement_via_object]
//# 239
pub trait Unsize<T: PointeeSized>: PointeeSized {
    // Empty.
}

//# 243
/// Required trait for constants used in pattern matches.
///
/// Constants are only allowed as patterns if (a) their type implements
/// `PartialEq`, and (b) interpreting the value of the constant as a pattern
/// is equivalent to calling `PartialEq`. This ensures that constants used as
/// patterns cannot expose implementation details in an unexpected way or
/// cause semver hazards.
///
/// This trait ensures point (b).
/// Any type that derives `PartialEq` automatically implements this trait.
///
/// Implementing this trait (which is unstable) is a way for type authors to explicitly allow
/// comparing const values of this type; that operation will recursively compare all fields
/// (including private fields), even if that behavior differs from `PartialEq`. This can make it
/// semver-breaking to add further private fields to a type.
#[unstable(feature = "structural_match", issue = "31434")]
#[diagnostic::on_unimplemented(message = "the type `{Self}` does not `#[derive(PartialEq)]`")]
//# It is a compiler-internal marker trait automatically generated by #[derive(PartialEq)] to
//# tell rustc that a type's PartialEq implementation simply compares its fields structurally —
//# which permits constants of that type to be used in match patterns!
//#
//# When you match a variable against a const value of a custom struct or enum (const ZERO:
//# MyStruct = MyStruct { a: 0 }; match val { ZERO => ... }), rustc turns that pattern into
//# field-by-field structural comparisons rather than calling your custom PartialEq::eq method
//# at runtime.
//# If a user hand-wrote a custom impl PartialEq for MyStruct with arbitrary side effects or
//# custom equality logic, matching against MY_CONST would silently ignore their custom eq
//# method!
//# To prevent that bug, rustc requires the type to implement StructuralPartialEq before
//# allowing const values of that type in match patterns.
#[lang = "structural_peq"]
//# 261
pub trait StructuralPartialEq {
    // Empty.
}

//# 279
/// Types whose values can be duplicated simply by copying bits.
#[stable(feature = "rust1", since = "1.0.0")]
#[lang = "copy"]
// FIXME(matthewjasper) This allows copying a type that doesn't implement
// `Copy` because of unsatisfied lifetime bounds (copying `A<'_>` when only
// `A<'static>: Copy` and `A<'_>: Clone`).
// We have this attribute here for now only because there are quite a few
// existing specializations on `Copy` that already exist in the standard
// library, and there's no way to safely have this behavior right now.
//# Internal compiler attribute that allows an unsafe marker trait (most notably Copy)
//# to be used in min_specialization impl blocks, even though users can manually write
//# impl Copy for MyType.
//#
//# Why Copy Uses #[rustc_unsafe_specialization_marker] Instead of #[rustc_specialization_trait]
//# - The Problem with Normal Traits in Specialization: In min_specialization,
//# #[rustc_specialization_trait] normally requires that a trait cannot be implemented conditionally
//# on lifetimes (e.g., impl<'a> MyTrait for MyStruct<'a> where 'a: 'static). Because Copy can be
//# implemented manually by users (impl Copy for MyStruct), rustc's standard #[rustc_specialization_trait]
//# check would normally reject Copy unless it had an explicit opt-in.
//# - Why Copy Is Still Safe to Specialize On: In Rust, rustc enforces strict compiler rules on every
//# impl Copy:
//#     - A type can only implement Copy if all of its fields are Copy and it has no Drop implementation.
//#     - It is illegal in Rust to write impl Copy for MyStruct<'static> (a lifetime-restricted Copy
//#     implementation).
//#     - Because Copy is an unsafe-to-violate contract enforced by the compiler, Copy can never depend
//#     on erased lifetimes.
//# - What #[rustc_unsafe_specialization_marker] Does:
//#     - Tells rustc's min_specialization checker: "Trust that Copy has no lifetime-dependent impls,
//#     so where T: Copy is permitted in specialized impl blocks."
//#     - Enforces that the trait has no associated items (no methods, no associated types, no associated
//#     constants—purely an empty marker trait).
#[rustc_unsafe_specialization_marker]
//# This gives rustc a stable internal name to find standard library items so it can
//# generate helpful error messages, lints, and fix suggestions.
//# It needs '#![feature(rustc_attrs)]'
#[rustc_diagnostic_item = "Copy"]
//# 468
pub trait Copy: Clone {
    // Empty.
    //# It needs Clone
}

//# 472
/// Derive macro generating an impl of the trait `Copy`.
#[rustc_builtin_macro]
#[stable(feature = "builtin_macro_prelude", since = "1.38.0")]
//# internal compiler attribute that lets the code expanded by that macro call unstable core features inside
//# user crates without forcing those user crates to enable #![feature(core_intrinsics, derive_clone_copy)].
//#
//# When a user writes #[derive(Clone, Copy)] on a struct or enum: rustc's built-in derive macro expands into
//# a generated impl Clone for MyStruct block right inside the user's crate. That generated code uses unstable
//# internal items gated behind core_intrinsics and derive_clone_copy to generate clean compile-time error
//# messages when a field isn't Clone or Copy). Without this attribute Every user crate writing #[derive(Clone)]
//# on stable Rust would fail to compile with error[E0658]: use of unstable library feature 'derive_clone_copy.
#[allow_internal_unstable(core_intrinsics, derive_clone_copy)]
//# 476
pub macro Copy($item:item) {
    /* compiler built-in */
}

//# 480
// Implementations of `Copy` for primitive types.
//
// Implementations that cannot be described in Rust
// are implemented in `traits::SelectionContext::copy_clone_conditions()`
// in `rustc_trait_selection`.
//# 485
marker_impls! {
    #[stable(feature = "rust1", since = "1.0.0")]
    Copy for
        usize, u8, u16, u32, u64, u128,
        isize, i8, i16, i32, i64, i128,
        //# f16 and f128 are unstable, so we need #![feature(f16)] and #![feature(f128)]
        f16, f32, f64, f128,
        bool, char,
        {T: PointeeSized} *const T,
        {T: PointeeSized} *mut T,

}

//# (the never type) exists so generic types containing ! — such as Result<T, !>
//# or Option<!>—can implement Clone and Copy.
//#
//# 497
#[unstable(feature = "never_type", issue = "35121")]
//# 498
impl Copy for ! {}

//# 500
/// Shared references can be copied, but mutable references *cannot*!
#[stable(feature = "rust1", since = "1.0.0")]
//# 501
impl<T: PointeeSized> Copy for &T {}

//# 525
/// Types for which it is safe to share references between threads.
///
/// This trait is automatically implemented when the compiler determines
/// it's appropriate.
///
/// The precise definition is: a type `T` is [`Sync`] if and only if `&T` is
/// [`Send`]. In other words, if there is no possibility of
/// [undefined behavior][ub] (including data races) when passing
/// `&T` references between threads.
///
/// As one would expect, primitive types like [`u8`] and [`f64`]
/// are all [`Sync`], and so are simple aggregate types containing them,
/// like tuples, structs and enums. More examples of basic [`Sync`]
/// types include "immutable" types like `&T`, and those with simple
/// inherited mutability, such as [`Box<T>`][box], [`Vec<T>`][vec] and
/// most other collection types. (Generic parameters need to be [`Sync`]
/// for their container to be [`Sync`].)
///
/// A somewhat surprising consequence of the definition is that `&mut T`
/// is `Sync` (if `T` is `Sync`) even though it seems like that might
/// provide unsynchronized mutation. The trick is that a mutable
/// reference behind a shared reference (that is, `& &mut T`)
/// becomes read-only, as if it were a `& &T`. Hence there is no risk
/// of a data race.
///
/// A shorter overview of how [`Sync`] and [`Send`] relate to referencing:
/// * `&T` is [`Send`] if and only if `T` is [`Sync`]
/// * `&mut T` is [`Send`] if and only if `T` is [`Send`]
/// * `&T` and `&mut T` are [`Sync`] if and only if `T` is [`Sync`]
///
/// Types that are not `Sync` are those that have "interior
/// mutability" in a non-thread-safe form, such as [`Cell`][cell]
/// and [`RefCell`][refcell]. These types allow for mutation of
/// their contents even through an immutable, shared reference. For
/// example the `set` method on [`Cell<T>`][cell] takes `&self`, so it requires
/// only a shared reference [`&Cell<T>`][cell]. The method performs no
/// synchronization, thus [`Cell`][cell] cannot be `Sync`.
///
/// Another example of a non-`Sync` type is the reference-counting
/// pointer [`Rc`][rc]. Given any reference [`&Rc<T>`][rc], you can clone
/// a new [`Rc<T>`][rc], modifying the reference counts in a non-atomic way.
///
/// For cases when one does need thread-safe interior mutability,
/// Rust provides [atomic data types], as well as explicit locking via
/// [`sync::Mutex`][mutex] and [`sync::RwLock`][rwlock]. These types
/// ensure that any mutation cannot cause data races, hence the types
/// are `Sync`. Likewise, [`sync::Arc`][arc] provides a thread-safe
/// analogue of [`Rc`][rc].
///
/// Any types with interior mutability must also use the
/// [`cell::UnsafeCell`][unsafecell] wrapper around the value(s) which
/// can be mutated through a shared reference. Failing to doing this is
/// [undefined behavior][ub]. For example, [`transmute`][transmute]-ing
/// from `&T` to `&mut T` is invalid.
///
/// See [the Nomicon][nomicon-send-and-sync] for more details about `Sync`.
///
/// [box]: ../../std/boxed/struct.Box.html
/// [vec]: ../../std/vec/struct.Vec.html
/// [cell]: crate::cell::Cell
/// [refcell]: crate::cell::RefCell
/// [rc]: ../../std/rc/struct.Rc.html
/// [arc]: ../../std/sync/struct.Arc.html
/// [atomic data types]: crate::sync::atomic
/// [mutex]: ../../std/sync/struct.Mutex.html
/// [rwlock]: ../../std/sync/struct.RwLock.html
/// [unsafecell]: crate::cell::UnsafeCell
/// [ub]: ../../reference/behavior-considered-undefined.html
/// [transmute]: crate::mem::transmute
/// [nomicon-send-and-sync]: ../../nomicon/send-and-sync.html
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "Sync"]
#[lang = "sync"]
#[rustc_on_unimplemented(
    on(
        Self = "core::cell::once::OnceCell<T>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::OnceLock` instead"
    ),
    on(
        Self = "core::cell::Cell<u8>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicU8` instead",
    ),
    on(
        Self = "core::cell::Cell<u16>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicU16` instead",
    ),
    on(
        Self = "core::cell::Cell<u32>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicU32` instead",
    ),
    on(
        Self = "core::cell::Cell<u64>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicU64` instead",
    ),
    on(
        Self = "core::cell::Cell<usize>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicUsize` instead",
    ),
    on(
        Self = "core::cell::Cell<i8>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicI8` instead",
    ),
    on(
        Self = "core::cell::Cell<i16>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicI16` instead",
    ),
    on(
        Self = "core::cell::Cell<i32>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicI32` instead",
    ),
    on(
        Self = "core::cell::Cell<i64>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicI64` instead",
    ),
    on(
        Self = "core::cell::Cell<isize>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicIsize` instead",
    ),
    on(
        Self = "core::cell::Cell<bool>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicBool` instead",
    ),
    on(
        all(
            Self = "core::cell::Cell<T>",
            not(Self = "core::cell::Cell<u8>"),
            not(Self = "core::cell::Cell<u16>"),
            not(Self = "core::cell::Cell<u32>"),
            not(Self = "core::cell::Cell<u64>"),
            not(Self = "core::cell::Cell<usize>"),
            not(Self = "core::cell::Cell<i8>"),
            not(Self = "core::cell::Cell<i16>"),
            not(Self = "core::cell::Cell<i32>"),
            not(Self = "core::cell::Cell<i64>"),
            not(Self = "core::cell::Cell<isize>"),
            not(Self = "core::cell::Cell<bool>")
        ),
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock`",
    ),
    on(
        Self = "core::cell::RefCell<T>",
        note = "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` instead",
    ),
    message = "`{Self}` cannot be shared between threads safely",
    label = "`{Self}` cannot be shared between threads safely"
)]
//# 671
pub unsafe auto trait Sync {
    // FIXME(estebank): once support to add notes in `rustc_on_unimplemented`
    // lands in beta, and it has been extended to check whether a closure is
    // anywhere in the requirement chain, extend it as such (#48534):
    // ```
    // on(
    //     closure,
    //     note="`{Self}` cannot be shared safely, consider marking the closure `move`"
    // ),
    // ```

    // Empty
}

#[stable(feature = "rust1", since = "1.0.0")]
//# 686
impl<T: PointeeSized> !Sync for *const T {}
#[stable(feature = "rust1", since = "1.0.0")]
//# 688
impl<T: PointeeSized> !Sync for *mut T {}

//# 690
/// Zero-sized type used to mark things that "act like" they own a `T`.
///
/// Adding a `PhantomData<T>` field to your type tells the compiler that your
/// type acts as though it stores a value of type `T`, even though it doesn't
/// really. This information is used when computing certain safety properties.
///
/// For a more in-depth explanation of how to use `PhantomData<T>`, please see
/// [the Nomicon](../../nomicon/phantom-data.html).
#[lang = "phantom_data"]
#[stable(feature = "rust1", since = "1.0.0")]
//# 825
pub struct PhantomData<T: PointeeSized>;

//# 827
#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> Hash for PhantomData<T> {
    #[inline]
    fn hash<H: Hasher>(&self, _: &mut H) {}
}

//# 833
#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> cmp::PartialEq for PhantomData<T> {
    fn eq(&self, _other: &PhantomData<T>) -> bool {
        true
    }
}

//# 840
#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> cmp::Eq for PhantomData<T> {}

//# 843
#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> cmp::PartialOrd for PhantomData<T> {
    fn partial_cmp(&self, _other: &PhantomData<T>) -> Option<cmp::Ordering> {
        Option::Some(cmp::Ordering::Equal)
    }
}

//# 850
#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> cmp::Ord for PhantomData<T> {
    fn cmp(&self, _other: &PhantomData<T>) -> cmp::Ordering {
        cmp::Ordering::Equal
    }
}

//# 857
#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> Copy for PhantomData<T> {}

//# 860
#[stable(feature = "rust1", since = "1.0.0")]
impl<T: PointeeSized> Clone for PhantomData<T> {
    fn clone(&self) -> Self {
        Self
    }
}

//# 867
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_unstable(feature = "const_default", issue = "143894")]
impl<T: PointeeSized> const Default for PhantomData<T> {
    fn default() -> Self {
        Self
    }
}

//# 878
/// Compiler-internal trait used to indicate the type of enum discriminants.
///
/// This trait is automatically implemented for every type and does not add any
/// guarantees to [`mem::Discriminant`]. It is **undefined behavior** to transmute
/// between `DiscriminantKind::Discriminant` and `mem::Discriminant`.
///
/// [`mem::Discriminant`]: crate::mem::Discriminant
#[unstable(
    feature = "discriminant_kind",
    issue = "none",
    reason = "this trait is unlikely to ever be stabilized, use `mem::discriminant` instead"
)]
#[lang = "discriminant_kind"]
#[rustc_deny_explicit_impl]
#[rustc_do_not_implement_via_object]
//# 893
pub trait DiscriminantKind {
    /// The type of the discriminant, which must satisfy the trait
    /// bounds required by `mem::Discriminant`.
    #[lang = "discriminant_type"]
    type Discriminant: Clone + Copy + Debug + Eq + PartialEq + Hash + Send + Sync/* + Unpin*/;
}

//# 900
/// Used to determine whether a type contains
/// any `UnsafeCell` internally, but not through an indirection.
/// This affects, for example, whether a `static` of that type is
/// placed in read-only static memory or writable static memory.
/// This can be used to declare that a constant with a generic type
/// will not contain interior mutability, and subsequently allow
/// placing the constant behind references.
///
/// # Safety
///
/// This trait is a core part of the language, it is just expressed as a trait in libcore for
/// convenience. Do *not* implement it for other types.
// FIXME: Eventually this trait should become `#[rustc_deny_explicit_impl]`.
// That requires porting the impls below to native internal impls.
#[lang = "freeze"]
#[unstable(feature = "freeze", issue = "121675")]
//# triggered first by 'T: [const] Destruct' in pub const fn unwrap_or
//# 909
pub unsafe auto trait Freeze {}

//# 946
/// Types that do not require any pinning guarantees.
///
/// For information on what "pinning" is, see the [`pin` module] documentation.
///
/// Implementing the `Unpin` trait for `T` expresses the fact that `T` is pinning-agnostic:
/// it shall not expose nor rely on any pinning guarantees. This, in turn, means that a
/// `Pin`-wrapped pointer to such a type can feature a *fully unrestricted* API.
/// In other words, if `T: Unpin`, a value of type `T` will *not* be bound by the invariants
/// which pinning otherwise offers, even when "pinned" by a [`Pin<Ptr>`] pointing at it.
/// When a value of type `T` is pointed at by a [`Pin<Ptr>`], [`Pin`] will not restrict access
/// to the pointee value like it normally would, thus allowing the user to do anything that they
/// normally could with a non-[`Pin`]-wrapped `Ptr` to that value.
///
/// The idea of this trait is to alleviate the reduced ergonomics of APIs that require the use
/// of [`Pin`] for soundness for some types, but which also want to be used by other types that
/// don't care about pinning. The prime example of such an API is [`Future::poll`]. There are many
/// [`Future`] types that don't care about pinning. These futures can implement `Unpin` and
/// therefore get around the pinning related restrictions in the API, while still allowing the
/// subset of [`Future`]s which *do* require pinning to be implemented soundly.
///
/// For more discussion on the consequences of [`Unpin`] within the wider scope of the pinning
/// system, see the [section about `Unpin`] in the [`pin` module].
///
//# !Unpin is a negative trait implementation (impl !Unpin for MyType {}) that opts a type out of
//# Rust's Unpin auto trait, signaling to the compiler that the value cannot be safely moved in 
//# memory once it has been pinned (Pin<&mut T>).
//#
//# !Unpin MAY store self-referential pointers (pointers into its own fields) or rely on a fixed
//# memory address (such as intrusive linked-list nodes or DMA buffers on bare-metal targets).
//# Moving it AFTER PINNING would leave dangling pointers or corrupt hardware state.
//#
/// `Unpin` has no consequence at all for non-pinned data. In particular, [`mem::replace`] happily
/// moves `!Unpin` data, which would be immovable when pinned ([`mem::replace`] works for any
/// `&mut T`, not just when `T: Unpin`).
///
/// *However*, you cannot use [`mem::replace`] on `!Unpin` data which is *pinned* by being wrapped
/// inside a [`Pin<Ptr>`] pointing at it. This is because you cannot (safely) use a
/// [`Pin<Ptr>`] to get a `&mut T` to its pointee value, which you would need to call
/// [`mem::replace`], and *that* is what makes this system work.
///
/// So this, for example, can only be done on types implementing `Unpin`:
///
/// ```rust
/// # #![allow(unused_must_use)]
/// use std::mem;
/// use std::pin::Pin;
///
/// let mut string = "this".to_string();
/// let mut pinned_string = Pin::new(&mut string);
///
/// // We need a mutable reference to call `mem::replace`.
/// // We can obtain such a reference by (implicitly) invoking `Pin::deref_mut`,
/// // but that is only possible because `String` implements `Unpin`.
/// mem::replace(&mut *pinned_string, "other".to_string());
/// ```
///
/// This trait is automatically implemented for almost every type. The compiler is free
/// to take the conservative stance of marking types as [`Unpin`] so long as all of the types that
/// compose its fields are also [`Unpin`]. This is because if a type implements [`Unpin`], then it
/// is unsound for that type's implementation to rely on pinning-related guarantees for soundness,
/// *even* when viewed through a "pinning" pointer! It is the responsibility of the implementor of
/// a type that relies upon pinning for soundness to ensure that type is *not* marked as [`Unpin`]
/// by adding [`PhantomPinned`] field. For more details, see the [`pin` module] docs.
///
/// [`mem::replace`]: crate::mem::replace "mem replace"
/// [`Future`]: crate::future::Future "Future"
/// [`Future::poll`]: crate::future::Future::poll "Future poll"
/// [`Pin`]: crate::pin::Pin "Pin"
/// [`Pin<Ptr>`]: crate::pin::Pin "Pin"
/// [`pin` module]: crate::pin "pin module"
/// [section about `Unpin`]: crate::pin#unpin "pin module docs about unpin"
/// [`unsafe`]: ../../std/keyword.unsafe.html "keyword unsafe"
#[stable(feature = "pin", since = "1.33.0")]
#[diagnostic::on_unimplemented(
    note = "consider using the `pin!` macro\nconsider using `Box::pin` if you need to access the pinned value outside of the current scope",
    message = "`{Self}` cannot be unpinned"
)]
#[lang = "unpin"]
//# 1016
pub auto trait Unpin {}

//# 1053
/// A marker for types that can be dropped.
///
/// This should be used for `[const]` bounds,
/// as non-const bounds will always hold for every type.
#[unstable(feature = "const_destruct", issue = "133214")]
#[rustc_const_unstable(feature = "const_destruct", issue = "133214")]
#[lang = "destruct"]
#[rustc_on_unimplemented(message = "can't drop `{Self}`", append_const_msg)]
//# triggered first by 'T: [const] Destruct' in pub const fn unwrap_or
//# 1063
pub const trait Destruct {}

//# 1065
/// A marker for tuple types.
///
/// The implementation of this trait is built-in and cannot be implemented
/// for any user type.
#[unstable(feature = "tuple_trait", issue = "none")]
#[lang = "tuple_trait"]
#[diagnostic::on_unimplemented(message = "`{Self}` is not a tuple")]
#[rustc_deny_explicit_impl]
#[rustc_do_not_implement_via_object]
//# 1074
pub trait Tuple {}