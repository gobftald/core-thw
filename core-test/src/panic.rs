use core::panic::PanicInfo;
use crate::println;

#[cfg(feature = "panic_location")]
use core::fmt::Formatter;

#[cfg(feature = "panic_location")]
pub use crate::fmt::UartPrint;

//# since we got as a reference
#[cfg(feature = "panic_location")]
impl UartPrint for &PanicInfo<'_> {
    fn uart_fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(self, f)
    }
}

#[panic_handler]
fn panic_handler(info: &PanicInfo<'_>) -> ! {
    //# LLVM sees Location::fmt is never called and removes its instructions
    //# Location::fmt code (.text)
    //#
    //# BUT every #[track_caller] function (panic_fmt, unwrap, expect, panic_bounds_check)
    //# still receives a loc: &'static Location pointer argument and embeds the static Location
    //# + filename string into .rodata.
    //# Location structs & file strings (.rodata)
    //#
    //# So further minimise code size we also need '"-Z", "location-detail=none"'.
    //# When it set, rustc stops generating per-call-site Location structs and filename strings
    //# altogether, and collapses Location::caller() to a single shared dummy location.
    //# Ofcourse '"-C", "force-frame-pointers=yes"' should be switched off.
    #[cfg(not(feature = "panic_location"))]
    println!(info.message());

    #[cfg(feature = "panic_location")]
    println!(info);

    //# It needs '"-C", "force-frame-pointers=yes"'
    //# Ofcourse '"-Z", "location-detail=none",' should be switched off
    #[cfg(feature = "backtrace")]
    {
        println!("Backtrace:");

        let mut fp: usize;
        unsafe {
            core::arch::asm!("mv {}, s0", out(reg) fp, options(nomem, nostack));
        }

        // based on linker script: (ld/qemu-memory.x)
        const RAM_START: usize = 0x8000_0000;
        const RAM_END: usize = 0x8010_0000;

        let mut depth = 0;

        //# Without fp >= RAM_START + 8, (fp - 4) wraps to 0xffff_fffc and dereferencing it
        //# triggers a load access fault inside the panic handler!
        while fp >= RAM_START + 8 && fp <= RAM_END && fp % 4 == 0 && depth < 32 {
            unsafe {
                let ra = *((fp - 4) as *const usize);
                let prev_fp = *((fp - 8) as *const usize);
                if ra == 0 {
                    break;
                }
                println!("  #", depth, ": ", core::fmt::Hex((ra.saturating_sub(4)) as u32));
                if prev_fp <= fp {
                    break;
                }
                fp = prev_fp;
            }
            depth += 1;
        }
    }

    crate::rt::qemu_exit(0)
}

/*
4-Tier Panic & Size Progression

Absolute Minimal:
    - Configuration: core with features = ["panic_immediate_abort"] + -Z location-detail=none Executes
    intrinsics::abort()
        - What Runs on Panic: Executes intrinsics::abort() (unimp / ebreak) right at the panic site — never
        formats strings and never calls #[panic_handler].
            - Code / .rodata Cost: Smallest possible (near-zero panic overhead).

Message-Only Panic:
    - Configuration: panic = "abort" (this is the default in no_std in riscv32imc-unknown-none-elf)
    + -Z location-detail=none (no backtrace feature)
        - What Runs on Panic: Calls #[panic_handler] and prints info.message() over UART,
        with no file:line:col strings or Location structs in .rodata.
            - Code / .rodata Cost: Very small (only your format strings + ufmt).

Panic + Source Location:
    - Configuration: panic = "abort" (remove -Z location-detail=none; no force-frame-pointers needed yet)
        - What Runs on Panic: Prints panicked at file:line:col:\n<message> over UART, without paying
        per-function frame pointer prologues.
            - Code / .rodata Cost: Moderate (Location structs + file-path strings in .rodata)

Full Panic + Backtrace
    - Configuration: panic = "abort" + -C force-frame-pointers=yes + --features backtrace (plus debug = 1 on host)
        - What Runs on Panic: Prints panicked at file:line:col:\n<message> plus the full s0 frame-pointer return 
        address chain (symbolizable via llvm-symbolizer).
            - Code / .rodata Cost: Largest (+4–8 bytes per function for s0 prologues + ~200 bytes for the walk loop).



*/
