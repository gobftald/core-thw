//# Silences rustc's default-on internal_features compiler lint,
//# which warns whenever a crate enables compiler-internal #![feature(...)]
#![allow(internal_features)]
#![feature(no_core, compiler_builtins)]

//# Tells the compiler not to auto-inject extern crate std;
//# or extern crate core; and not to import the standard prelude.
#![no_core]

//# Satisfies rustc's frontend/crate-graph check so rustc doesn't complain
//# about a missing compiler_builtins crate in #![no_core].
#![compiler_builtins]

//# the physical library is at '.empty-sysroot/libcompiler_builtins.a'
//# see ' "-C", "link-arg=.empty-sysroot/libcompiler_builtins.a", ' in config.toml
