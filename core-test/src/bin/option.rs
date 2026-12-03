//# if no_core - Rust does nothing (it is why we need to import core)
//# if no_std - automatically prepends two hidden declarations to every crate root
//# - extern crate core;
//# - extern crate compiler_builtins;
//# #[prelude_import]
//# use core::prelude::rust_2024::*;
//# if neither no_core nor no_std - inject std instead of core
#![no_std]
#![no_main]

// 'use path as _;' only suppresses the unused_imports warning for traits 
#[allow(unused_imports)]
// Pulls _start and qemu_exit from core-test/src/lib.rs into the linked binary
// Pulls all commonly used stuffs as well defined in prelude
use core_test::{_start as _, prelude::*};

#[unsafe(no_mangle)]
//# no '-> !' if we want to use SIFIVE_TEST_ADDR
pub extern "C" fn main() -> i32 {
    let nums: &[u32] = &[10, 20, 30];
    println!("nums = ", nums, ", hex = ", Hex(0x1000_0000));
    println!("float = ", 3.14159f32, ", flag = ", true, ", ch = ", 'a');

    0
}
