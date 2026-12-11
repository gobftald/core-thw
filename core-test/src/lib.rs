#![no_core]
#![feature(no_core)]
#![feature(min_specialization)]     // for 'default fn uart_fmt'
#![feature(formatting_options)]     // for 'fn Formatter::new'
pub extern crate core;

mod rt;
pub use rt::_start;

mod panic;

mod uart;

//mod fmt;
pub mod fmt;
// publish for print and println macros
pub use fmt::_uart_print;


pub mod prelude {
    pub use core::fmt::Hex;
    pub use crate::fmt::UartWriter;
    pub use crate::{print, println};
}
