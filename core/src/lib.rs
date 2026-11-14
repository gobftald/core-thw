#![no_core]                     // w/o: e.g. found duplicate lang item `sized`
                                // the lang item is first defined in crate `core` (which `std` depends on)
#![feature(no_core)]            // the `#[no_core]` attribute is an experimental feature
                                // add `#![feature(no_core)]` to the crate attributes to enable
#![feature(lang_items)]         // w/o: lang items are subject to change
                                // add `#![feature(lang_items)]` to the crate attributes to enable
#![allow(internal_features)]    // the feature `lang_items` is internal to the compiler or standard library
                                // using it is strongly discouraged
#![feature(staged_api)]         // w/o: stability attributes may not be used outside of the standard library
                                // but it needs to maintain all such attributes in standard core
#![feature(fundamental)]        // see comments at #[fundamental]

// Because of #![feature(staged_api)] every single public (pub) item in the crate must
// explicitly declare its stability.
// 
// This exists exclusively for Rust's own built-in standard libraries (core, alloc, std,
// proc_macro, and test) to coordinate feature gates across Rust's 6-week release cycle.
// 
// It should be declared in lib.rs for modules, above the pub mod or inside mod with #![stable(...)]
// or #![unstable(...)].
// It should also be declared in modules for pub trait, struct, enum, variant, or function with
// ![stable(...)] or ![unstable(...)].
// Finally it should also be declared at create level like this:
#![stable(feature = "core", since = "1.6.0")]

#[stable(feature = "rust1", since = "1.0.0")]
pub mod marker {
    // Why Sized, MetaSized and PointeeSized are needed:
    //
    // even the empty 'pub extern "C" fn _start() -> !' in core_test/main gives error:
    // error: requires `sized` lang_item
    //
    // the compiler checks whether the return type of every function (! in _start() -> !)
    // is Sized during ABI and layout calculation.
    // ABI and return-slot check: When rustc lowers a function signature (especially extern "C") to
    // machine code, it inspects the return type (!, the never type) to determine how values are
    // returned in registers or on the stack.
    // Built-in Sized check on return types: As part of computing a type's layout and ABI (layout_of),
    // rustc queries whether the return type implements Sized (#[lang = "sized"]).
    //
    // No fallback in #![no_core]: Even though ! (never) is a built-in primitive type that never returns
    // at runtime, rustc cannot answer the query "is ! Sized?" until the #[lang = "sized"] trait (along
    // with its supertraits MetaSized and PointeeSized) has been defined and loaded into the crate.

    // In modern Rust he compiler's type system organizes size guarantees into a three-tier trait hierarchy:
    // PointeeSized, MetaSized, and Sized.
    //
    // 1. The Trait Hierarchy
    // Each trait adds a stricter guarantee about what the compiler knows at compile time:
    // PointeeSized         (Broadest: any valid pointee, even extern types with unknown metadata)
    // ^^^^supertrait
    // MetaSized            (Size & alignment can be computed at runtime from pointer metadata)
    // ^^^^supertrait
    // Sized                (Strictest: exact size & alignment are known statically at compile time)
    //
    // - PointeeSized (#[lang = "pointee_sized"]): The root bound for any type that can sit behind
    // a raw pointer (*const T) or reference (&T). It includes standard types, slices ([T]), trait
    // objects (dyn Trait), and extern type declarations whose size cannot even be determined at runtime.
    // - MetaSized (#[lang = "meta_sized"]): A subtrait of PointeeSized for types whose size and alignment
    // can be calculated from pointer metadata (such as the length of [T] or the vtable of dyn Trait).
    // Every Rust type except extern type implements MetaSized.
    // - Sized (#[lang = "sized"]): A subtrait of MetaSized for types whose exact byte size and alignment
    // are fixed constants at compile time (primitives, structs with sized fields, enums, pointers).
    //
    // 2. Why They Are Necessary in #![no_core]
    // Even if your own code only uses fixed-size integers and enums, rustc requires all three lang items
    // for basic type-checking and implicit bounds:
    // - Implicit Generic Bounds: Whenever you write <T> (like pub enum Option<T>), rustc silently desugars
    // it to <T: Sized>. Without the Sized lang item, no generic type or function can be compiled.
    // - Implicit Trait Bounds (?Sized): Whenever you write trait Foo {} or T: ?Sized, rustc needs MetaSized
    // and PointeeSized as the default upper bounds on Self and type parameters so pointers (*const T, &T)
    // remain legal for unsized types.
    // - Compiler-Synthesized Implementations: Unlike normal traits, Sized, MetaSized, and PointeeSized
    // cannot be manually implemented with impl Sized for u32 {}. Marking them with #[lang = "..."] instructs
    // rustc to automatically synthesize implementations for every qualifying type based on its layout.
    //
    // ?Sized means "may or may not be Sized"—it opts a type parameter out of Rust's automatic Sized
    // requirement. Why it exists?
    //
    // In Rust, every generic type parameter has an implicit Sized bound by default:
    // - Writing fn foo<T>(x: &T) actually means fn foo<T: Sized>(x: &T).
    // - Because of that implicit bound, foo cannot accept dynamically sized types (DSTs) like string slices
    // (str), slices ([u8]), or trait objects (dyn Trait).
    //
    // Key Rules for ?Sized
    // - Must be behind a pointer or reference: Because the compiler does not know the stack size of an
    // unsized type at compile time, a T: ?Sized parameter cannot be passed directly by value
    // (fn foo<T: ?Sized>(x: T) is illegal). It must sit behind indirection like &T, &mut T, *const T,
    // or Box<T>.
    // - Only works with Sized: Rust does not allow ? on arbitrary traits (there is no ?Clone or ?Copy).
    // The ? syntax is a special language rule exclusively for relaxing default bounds like Sized.
    // - Connection to MetaSized / PointeeSized: Under the hood in modern rustc, writing T: ?Sized relaxes
    // the implicit T: Sized bound down to T: MetaSized (so pointers like &T still know how to compute T's
    // size and alignment at runtime).

    /// Types with a constant size known at compile time.
    #[lang = "sized"]
    // #[fundamental] tells the Rust compiler's coherence (orphan rule) checker that Sized, MetaSized,
    // and PointeeSized have special, fixed behavior across all crates so downstream crates can safely
    // write generic trait implementations without triggering coherence conflicts.
    //
    // Overriding standard orphan rules: Normally, Rust prevents downstream crates from implementing
    // a foreign trait for a foreign type (or writing blanket impl<T> ForeignTrait for LocalType<T>)
    // if a future version of core might add a conflicting implementation.
    //
    // Negative reasoning guarantee: Marking Sized as #[fundamental] promises the compiler that core
    // will never dynamically add Sized to a type that is currently unsized (?Sized). Because of this
    // guarantee, downstream crates can rely on whether a type implements Sized or not when writing
    // impl blocks.
    //
    // In short, #[fundamental] locks down the coherence rules for Sized, MetaSized, and PointeeSized
    // so any downstream crate (like our core-test binary) can implement traits for its own types cleanly
    // without orphan-rule errors.
    #[fundamental]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub trait Sized: MetaSized {}

    /// Types whose size can be determined from pointer metadata.
    #[lang = "meta_sized"]
    #[fundamental]
    #[unstable(feature = "sized_hierarchy", issue = "none")]
    pub trait MetaSized: PointeeSized {}

    /// Types that may or may not have a constant size known at compile time.
    #[lang = "pointee_sized"]
    #[fundamental]
    #[unstable(feature = "sized_hierarchy", issue = "none")]
    pub trait PointeeSized {}
}