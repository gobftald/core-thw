//! # The Rust Core Library
//!
//! The Rust Core Library is the dependency-free[^free] foundation of [The
//! Rust Standard Library](../std/index.html). It is the portable glue
//! between the language and its libraries, defining the intrinsic and
//! primitive building blocks of all Rust code. It links to no
//! upstream libraries, no system libraries, and no libc.
//!
//! [^free]: Strictly speaking, there are some symbols which are needed but
//!          they aren't always necessary.
//!
//! The core library is *minimal*: it isn't even aware of heap allocation,
//! nor does it provide concurrency or I/O. These things require
//! platform integration, and this library is platform-agnostic.

//# Because of #![feature(staged_api)] every single public (pub) item in the crate must
//# explicitly declare its stability.
//# 
//# This exists exclusively for Rust's own built-in standard libraries (core, alloc, std,
//# proc_macro, and test) to coordinate feature gates across Rust's 6-week release cycle.
//# 
//# It should be declared in lib.rs for modules, above the pub mod or inside mod with #![stable(...)]
//# or #![unstable(...)].
//# It should also be declared in modules for pub trait, struct, enum, variant, or function with
//# ![stable(...)] or ![unstable(...)].
//# Finally it should also be declared at create level like this:

//# 46
#![stable(feature = "core", since = "1.6.0")]

//# 75
#![no_core]                     //# w/o: e.g. found duplicate lang item `sized`
                                //# the lang item is first defined in crate `core` (which `std` depends on)
//# 76
#![rustc_coherence_is_core]     //# triggered first by the first inherent (trait) implementation which was
                                //# 'impl u8'
//
//# 79
// Lints:
#![warn(missing_debug_implementations)] //# noticed at attributes #[allow(missing_debug_implementations)]
                                // at pub struct AssertParamIsEq<T: Eq + PointeeSized> in cmp module
#![allow(internal_features)]    //# the feature `lang_items` is internal to the compiler or standard library
                                //# using it is strongly discouraged
                                //# but we need in our learning implementation op core
//
//# 96
// Library features:
// tidy-alphabetical-start
#![feature(const_eval_select)]  //# triggered first by 'fn const_eval_select' in instrinsic module
#![feature(core_intrinsics)]    //# triggered first by 'pub const fn size_of<T>()' in intrinsic modul
#![feature(internal_impls_macro)]   //# triggered first by #[allow_internal_unstable(unsized_const_params)]
                                    //# at 'macro marker_impls'
#![feature(panic_internals)]    //# triggered first by const_panic! macro in panic module

//
//# 135
// Language features:
// tidy-alphabetical-start
#![feature(allow_internal_unsafe)]  //# triggered by format_args! macro in macros/builtin submodule
#![feature(allow_internal_unstable)]    //# triggered first by argument_new! macro in fmt/rt submodule
                                //# #[allow_internal_unstable(core_intrinsics, derive_clone_copy)] at
                                //# pub macro Copy($item:item) in marker module
#![feature(auto_traits)]        //# triggered first by 'T: [const] Destruct' in pub const fn unwrap_or
                                //# and fn clone_from in option module
#![feature(cfg_sanitize)]       //# triggered first by 
#![feature(const_destruct)]     //# triggered first by 'dropable' values, for self and default in
                                //# unwrap_or(self, default: T) in option module
                                //# and self in fn clone_from(&mut self, source: &Self) in clone module
                                //# becasue of their const context
#![feature(const_precise_live_drops)]   //# triggered first by 'pub const fn is_some_and' in option module
#![feature(const_trait_impl)]   //# triggered first by 'T: [const] Destruct' in pub const fn unwrap_or in
                                //# option module
#![feature(coverage_attribute)] //# triggeed first at fn assert_receiver_is_total_eq(&self) in cmp module
#![feature(decl_macro)]         //# triggered first in by #[derive(...)] at 'enum Option' in option module
#![feature(derive_const)]       //# triggered first in by #[derive_cost(...)] at 'enum Option' in option module
#![feature(doc_notable_trait)]  //# triggered first in by 'trait Iterator' in iter/traits/iterator submodule
#![feature(extern_types)]       //# triggered first in by 'type VTable' in ptr/metadata submodules
#![feature(f16)]
#![feature(f128)]               //# triggered first by 'marker_impls! { Copy for f16 and f128 }
#![feature(optimize_attribute)] //# triggered first by 'fn panic_bounds_check' in panicking module
#![feature(fundamental)]        //# see comments at #[fundamental] in marker module
#![feature(intrinsics)]         //# triggered first by 'fn discriminant_value' in intrinsics module
#![feature(lang_items)]         //# w/o -> error msg: 'lang items are subject to change'
                                //# add `#![feature(lang_items)]` to the crate attributes to enable
#![feature(min_specialization)] //# triggered first by 'fn spec_next' in RangeIteratorImpl in iter/range module
#![feature(multiple_supertrait_upcastable)] //# triggered first by 'pub trait PartialOrd' from cmp module
#![feature(negative_impls)]     //# triggered first by 'impl<T: PointeeSized> !Send for *const T {}' in
                                //# marker module
#![feature(never_type)]         //# triggered first by 'impl Clone for !' in clone module
#![feature(no_core)]            //# the `#[no_core]` attribute is an experimental feature
                                //# add `#![feature(no_core)]` to the crate attributes to enable
#![feature(prelude_import)]     //# triggered first by 'use prelude::rust_2024::*;' in prelude module
#![feature(rustc_allow_const_fn_unstable)]  //# triggered first in pub const fn unwrap_or in option module
#![feature(rustc_attrs)]        //# triggered first by #[rustc_on_unimplemented in 'pub const trait Destruct'
                                //# in marker module
#![feature(rustdoc_internals)]  //# triggered first by #[doc(search_unbox)]
#![feature(staged_api)]         //# w/o -> 'stability attributes may not be used outside of the standard library'
                                //# but it needs to maintain all such attributes in standard core
#![feature(trait_alias)]        //# triggered first by 'trait Thin' in ptr/metadata submodule
#![feature(unboxed_closures)]   //# triggered first by 'pub const trait FnOnce<Args: Tuple>' in function
                                //# module

// tidy-alphabetical-end

//# 209
// allow using `core::` in intra-doc links
#[allow(unused_extern_crates)]
//# 211
extern crate self as core;

//# 213
/* The core prelude, not as all-encompassing as the std prelude */
// The compiler expects the prelude definition to be defined before it's use statement.
//# 215
pub mod prelude;

//# 217
#[prelude_import]
#[allow(unused)]
//# 219
use prelude::rust_2024::*;

//# 221
//# Controls macro visibility—when placed on a mod declaration, it exposes all #[macro_export]
//# or macro_rules! macros defined inside that module to all subsequent modules in the same crate,
//# and when placed on extern crate, it imports that external crate's macros into the current crate's scope.
//#
//# Normally, macro_rules! definitions are scoped strictly to the module where they are written
//# (and itschild modules).
//# Putting #[macro_use] above module name here makes internal helper macros—available across all later mod
//# declarations in core (option, result, slice, fmt, etc.) without needing explicit use imports.
#[macro_use]
mod macros;

//# 252
#[macro_use]
mod internal_macros;

//# pub use num::f64::*; would dump consts directly into the crate root (core::consts),
//# not core::f64::consts
//# 272
#[path = "num/f64.rs"]
pub mod f64;

//# 275
#[macro_use]
pub mod num;

//# 278
/* Core modules for ownership management */

//# 280
pub mod hint;
pub mod intrinsics;
pub mod mem;
pub mod ptr;

//# 287
/* Core language traits */

//# 290
pub mod clone;
pub mod cmp;
pub mod convert;

//# 293
pub mod default;
pub mod error;

//# 295
pub mod marker;
pub mod ops;

//# 298
/* Core types and methods on primitives */

//# 300
pub mod any;
pub mod array;

//# 313
pub mod iter;
//# 315
pub mod option;
pub mod panic;

//# 317
pub mod panicking;

//# 325
pub mod result;

//# 330
pub mod fmt;
pub mod hash;
pub mod slice;
pub mod str;

//# 377
#[stable(feature = "simd_arch", since = "1.27.0")]
//# 378
pub mod arch;
