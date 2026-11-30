#![no_core]
#![feature(no_core)]

pub extern crate core;

mod panic;
pub mod rt;
pub use rt::_start;

pub mod uart;
pub use uart::uart_puts;

//# using my custom ufmt module
use core::fmt::ufmt::{UDisplay, UWrite};

pub struct UartWriter;

impl UWrite for UartWriter {
    fn write_str(&mut self, s: &str) {
        crate::uart_puts(s);
    }
}

#[macro_export]
macro_rules! uart_print {
    ($($arg:expr),+ $(,)?) => {{
        let mut w = $crate::UartWriter;
        $(
            $crate::UDisplay::fmt(&$arg, &mut w);
        )+
    }};
}

#[macro_export]
macro_rules! uart_println {
    () => {{
        crate::uart_puts("\n");
    }};
    ($($arg:expr),+ $(,)?) => {{
        $crate::uart_print!($($arg),+);
        crate::uart_puts("\n");
    }};
}
