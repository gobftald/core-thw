//! Primitive traits and types representing basic properties of types.
//!
//! Rust types can be classified in various useful ways according to
//! their intrinsic properties. These classifications are represented
//! as traits.

//# 7
#![stable(feature = "rust1", since = "1.0.0")]

//# 19
use crate::hash::Hash;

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
    type Discriminant: Clone + Copy + Debug + Eq + PartialEq + Hash + Send + Sync + Unpin;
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