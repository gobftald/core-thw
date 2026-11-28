//# if no_core - Rust does nothing (it is why we need to import core)
//# if no_std - automatically prepends two hidden declarations to every crate root
//# - extern crate core;
//# - extern crate compiler_builtins;
//# #[prelude_import]
//# use core::prelude::rust_2024::*;
//# if neither no_core nor no_std - inject std instead of core
#![no_std]
#![no_main]

#![allow(internal_features)]
//# for using intrinsics in our code
#![feature(core_intrinsics)]

// 'use path as _;' only suppresses the unused_imports warning for traits 
#[allow(unused_imports)]
// Pulls _start and qemu_exit from core-test/src/lib.rs into the linked binary
use core_test::_start as _;

#[unsafe(no_mangle)]
//# no '-> !' if we want to use SIFIVE_TEST_ADDR
pub extern "C" fn main() -> i32 {
    //# restrict to copy otherwise it needs `drop_in_place` lang_item
    //# MIR is not clever since for every local variable whose type T is not proven Copy
    //# unconditionally prepares for drop (for both normal exit and panic unwind cleanup) 
    fn black_box<T: core::marker::Copy>(val: T) -> T {
        unsafe {
            // Reading via `volatile_load` forces LLVM to treat `val` as completely unknown at compile time
            core::intrinsics::volatile_load(&val)
        }
    }

    #[inline(never)]
    fn div_f64(a: f64, b: f64) -> f64 {
        a / b // Always emits `call __divdf3` on riscv32imc
    }

    let x = black_box(7.0_f64);
    let y = black_box(2.0_f64);
    let q = div_f64(x, y);
    if q < 3.49 || q > 3.51 {
        return 2;
    }

    0
}
