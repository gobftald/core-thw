//! On QEMU's -machine virt board, UART0 is mapped at physical address 0x1000_0000.
//! Because QEMU's virtual UART has an infinite transmit buffer, writing a byte to
//! 0x1000_0000 immediately prints that character to your terminal (-nographic).

/// QEMU's memory-mapped NS16550A UART transmit register
const UART0_BASE: u32 = 0x1000_0000;

/// Writing directly to trasmit register without waiting for any status flag/bit
/// is possible since this virtual UART has an infinite transmit buffer
pub fn uart_putc(byte: u8) {
    unsafe {
        core::arch::asm!(
            "sb {val}, 0({addr})",
            addr = in(reg) UART0_BASE,
            val = in(reg) byte,
            options(nostack, preserves_flags),
        );
    }
}

pub fn uart_puts(s: &str) {
    for &b in s.as_bytes() {
        if b == b'\n' {
            uart_putc(b'\r');
        }
        uart_putc(b);
    }
}
