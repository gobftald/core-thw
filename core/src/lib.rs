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
//
//# 79
// Lints:
#![allow(internal_features)]    //# the feature `lang_items` is internal to the compiler or standard library
                                //# using it is strongly discouraged
                                //# but we need in our learning implementation op core
//
//# 118
// Language features:
// tidy-alphabetical-start
#![feature(auto_traits)]        //# triggered first by 'T: [const] Destruct' in pub const fn unwrap_or
                                //# and fn clone_from
#![feature(const_destruct)]     //# triggered first by 'dropable' values, for self and default in
                                //# unwrap_or(self, default: T)
                                //# and self in fn clone_from(&mut self, source: &Self
                                //# becasue of their const context
#![feature(const_trait_impl)]   //# triggered first by 'T: [const] Destruct' in pub const fn unwrap_or
#![feature(fundamental)]        //# see comments at #[fundamental]
#![feature(lang_items)]         //# w/o -> error msg: 'lang items are subject to change'
                                //# add `#![feature(lang_items)]` to the crate attributes to enable
#![feature(no_core)]            //# the `#[no_core]` attribute is an experimental feature
                                //# add `#![feature(no_core)]` to the crate attributes to enable
#![feature(prelude_import)]     //# triggered first by 'use prelude::rust_2024::*;' in this file
#![feature(rustc_attrs)]        //# triggered first by #[rustc_on_unimplemented in 'pub const trait Destruct'
#![feature(staged_api)]         //# w/o -> 'stability attributes may not be used outside of the standard library'
                                //# but it needs to maintain all such attributes in standard core
// tidy-alphabetical-end

//# 193
// allow using `core::` in intra-doc links
#[allow(unused_extern_crates)]
extern crate self as core;

//# 197
/* The core prelude, not as all-encompassing as the std prelude */
// The compiler expects the prelude definition to be defined before it's use statement.
//# 199
pub mod prelude;

//# 201
#[prelude_import]
#[allow(unused)]
//# 203
use prelude::rust_2024::*;

//# 269
/* Core language traits */

//# 272
pub mod clone;
//# 278
pub mod marker;
pub mod ops;

//# 298
pub mod option;
