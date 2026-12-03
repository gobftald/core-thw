#![no_core]
#![feature(no_core)]

pub extern crate core;

mod panic;
pub mod rt;
pub use rt::_start;

pub mod uart;
pub use uart::{uart_puts, uart_putc};

//# using my custom ufmt module
pub use core::fmt::{UDisplay, UWrite, Hex};

//# making prelude which test programs (in src/bin) will import
pub mod prelude {
    pub use crate::{print, println, Hex};
}

pub struct UartWriter;

impl UWrite for UartWriter {
    fn write_str(&mut self, s: &str) {
        crate::uart_puts(s);
    }

    fn write_byte(&mut self, b: u8) {
        crate::uart_putc(b);
    }
}

#[macro_export]
macro_rules! print {
    ($($arg:expr),+ $(,)?) => {{
        $(
            $crate::UDisplay::fmt(&$arg, &mut $crate::UartWriter);
        )+
    }};
}

#[macro_export]
macro_rules! println {
    () => {{
        $crate::UWrite::write_byte(&mut $crate::UartWriter, b'\n');
    }};
    ($($arg:expr),+ $(,)?) => {{
        $crate::print!($($arg),+);
        $crate::UWrite::write_byte(&mut $crate::UartWriter, b'\n');
    }};
}
