use core::fmt::{Debug, Display, Formatter, Write};
use core::result::Result::Ok;


pub struct UartWriter;

impl Write for UartWriter {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        crate::uart::uart_puts(s);
        Ok(())
    }

    // Only for ASCII 'char'
    fn write_char(&mut self, c: char) -> core::fmt::Result {
        crate::uart::uart_putc(c as u8);
        Ok(())
    }
}

/// Helper trait so string literals (`"nums = "`) and `char` (`'\n'`) print
/// without extra quotes, while everything else (`Option`, slices, `Hex`, structs)
/// prints using `Debug`.
pub trait UartPrint {
    fn uart_fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result;
}

impl UartPrint for &str {
    fn uart_fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Display::fmt(self, f)
    }
}

impl UartPrint for char {
    fn uart_fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Display::fmt(self, f)
    }
}

//# Default fn uart_fmt uses Rust's nightly specialization feature (#![feature(min_specialization)] /
//# #![feature(specialization)]) to mark the blanket impl<T: Debug> UartPrint for T as a "fallback"
//# (overridable) implementation—allowing more specific implementations (impl UartPrint for &str and
//# impl UartPrint for char) to override it without causing a conflicting implementations (E0119)
//# compiler error!
//# Because in Rust, a single type cannot have two separate implementations of the same trait (UartPrint) —
//# and since &str and char ALREADY implement Debug, the blanket impl<T: Debug> UartPrint for T already
//# applies to T = &str and T = char, so writing a second impl UartPrint for &str or impl UartPrint for
//# char without default creates two competing implementations for the exact same type (E0119: conflicting
//# implementations of trait UartPrint)!
impl<T: Debug> UartPrint for T {
    default fn uart_fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Debug::fmt(self, f)
    }
}

//# leading underscore on a pub function name (_uart_print) is a Rust naming convention signaling
//# "internal macro-expansion plumbing—do not call this directly in application code."
pub fn _uart_print<T: UartPrint>(val: &T) {
    let _ = val.uart_fmt(&mut Formatter::new(&mut UartWriter));
}

#[macro_export]
macro_rules! print {
    ($($arg:expr),+ $(,)?) => {{
        $(
            $crate::_uart_print(&$arg);
        )+
    }};
}

#[macro_export]
macro_rules! println {
    () => {{
        $crate::_uart_print(&'\n');
    }};
    ($($arg:expr),+ $(,)?) => {{
        $crate::print!($($arg),+, '\n');
    }};
}

//# advantage of my print and println macros
//# - Zero format_args! overhead at call sites: Each argument expands directly to _uart_print(&arg),
//# which LLVM monomorphizes and inlines into direct UartWriter writes.
//# - Automatic Display → Debug fallback: Printable types (&str, integers, Hex, PanicInfo) format
//# cleanly without quotes, while #[derive(Debug)] types (Some(42), Err(...)) print automatically
//# without needing {:?} format strings.
//# - Zero extra imports in test binaries: Callers just invoke println!(...) directly without
//# importing core::fmt::Write.
