use core::panic::PanicInfo;

use crate::uart::uart_puts;

#[panic_handler]
fn panic_handler(_panic_info: &PanicInfo<'_>) -> ! {
    uart_puts("panic");
    loop {}
}