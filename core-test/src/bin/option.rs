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
#[allow(unused_imports)]
use core_test::prelude::*;

#[unsafe(no_mangle)]
//# no '-> !' if we want to use SIFIVE_TEST_ADDR
pub extern "C" fn main() -> i32 {
    test_unwind();

    0
}

struct Guard<'a> {
    name: &'a str,
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        // Under `panic = "unwind"`, this prints in reverse order (`inner`, then `outer`).
        // Under `panic = "abort"` (default on `riscv32imc-unknown-none-elf`), this NEVER runs!
        println!("Dropping guard: {}", self.name);
    }
}

fn inner_panic() {
    let _g2 = Guard { name: "inner" };
    panic!("intentional panic inside inner_panic: code = {}", 42);
}

pub fn test_unwind() {
    let _g1 = Guard { name: "outer" };
    inner_panic();
}
