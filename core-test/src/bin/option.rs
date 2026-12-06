//# if no_core - Rust does nothing (it is why we need to import core)
//# if no_std - automatically prepends two hidden declarations to every crate root
//# - extern crate core;
//# - extern crate compiler_builtins;
//# #[prelude_import]
//# use core::prelude::rust_2024::*;
//# if neither no_core nor no_std - inject std instead of core
#![no_std]
#![no_main]

// Pulls all commonly used stuffs
use core_test::prelude::*;


#[unsafe(no_mangle)]
//# no '-> !' if we want to use SIFIVE_TEST_ADDR
pub extern "C" fn main() -> i32 {
    let nums: &[u32] = &[10, 20, 30];
    println!("nums = ", nums, ", hex = ", Hex(0x1000_0000));
    println!("float = ", 3.14159f32, ", flag = ", true, ", ch = ", 'a');

    // test #[derive(Debug)] with Option
    println!("Some = ", Some(5));

    // test ptr format
    println!("a ptr = ", &5 as *const i32);

    #[derive(Debug)]
    #[allow(dead_code)]
    struct S {
        one: u32,
        two: &'static str,
    }
    let s = S { one: 5, two: "haho" };

    #[derive(Debug)]
    #[allow(dead_code)]
    struct P(u32);
    let p = P(5);
    println!("p = ", &p);

    0
}
