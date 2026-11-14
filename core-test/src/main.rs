#![no_core]
#![no_main]
#![feature(no_core)]

extern crate core;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    loop {}
}