#![no_core]
#![no_main]
#![feature(no_core)]

extern crate core;
extern crate core_test;

// 'use path as _;' only suppresses the unused_imports warning for traits 
#[allow(unused_imports)]
// Pulls _start and qemu_exit from core-test/src/lib.rs into the linked binary
use core_test::_start as _;

use core_test::uart::{uart_putc, uart_puts};

#[unsafe(no_mangle)]
//# no '-> !' if we want to use SIFIVE_TEST_ADDR
pub extern "C" fn main() -> i32 {
    uart_putc(b'h');
    uart_putc(b'a');
    uart_putc(b'h');
    uart_putc(b'o');
    uart_putc(b'\n');

    uart_puts("haho\n");
    0
}