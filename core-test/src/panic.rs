use core::panic::PanicInfo;

use crate::uart::uart_puts;

#[panic_handler]
fn panic_handler(panic_info: &PanicInfo<'_>) -> ! {

    uart_puts("Panic occured!\n\nPanicInfo: ");

    uart_puts(panic_info.message().as_str().unwrap_or("no panic message"));

    loop {}
}