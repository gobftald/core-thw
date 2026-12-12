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
    match incremental_fmt_test() {
        Ok(_) => 0,
        Err(_) => 1,
    }
}

use core::fmt::{self, ufmt};

fn incremental_fmt_test() -> fmt::Result {
    let mut w = UartWriter;

    // STEP 1: Triggers ONLY `Arguments::new_const(&["..."])` (0 arguments)
    let a1 = core::format_args!("Step 1: const literal\r\n");
    ufmt::write(&mut w, a1)?;

    // STEP 2: Triggers `Arguments::new_v1` + `Argument::new_display`
    let x = 42u32;
    let a2 = core::format_args!("Step 2: display x = {}\r\n", x);
    ufmt::write(&mut w, a2)?;

    // STEP 3: Triggers `Argument::new_debug` + `Option` / `DebugTuple`
    let opt = Some(-7i32);
    let a3 = core::format_args!("Step 3: debug opt = {:?}\r\n", opt);
    ufmt::write(&mut w, a3)?;
    let a3 = core::format_args!("Step 3: debug opt = {opt:?}\r\n");
    ufmt::write(&mut w, a3)?;

    // STEP 4: Triggers `Argument::new_pointer` (`{:p}`)
    let ptr = &x;
    let a4 = core::format_args!("Step 4: pointer &x = {:p}\r\n", ptr);
    ufmt::write(&mut w, a4)?;

    // STEP 5: Triggers `Arguments::new_v1_formatted` + `Placeholder` + `Count::Implied` + `Some(fmt)` loop
    let a5 = core::format_args!("Step 5: positional {1}, {0}\r\n", "first", "second");
    ufmt::write(&mut w, a5)?;

    let source = 1111u128;
    let a6 = core::format_args!("Step 6: lower_hex &x = {source:#x}\r\n");
    ufmt::write(&mut w, a6)?;

    Ok(())
}
