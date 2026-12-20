unsafe extern "Rust" {
    fn main() -> i32;
}

//# fn _start() -> # 0x80000000 ('ENTRY(_start)' in ld/qemu-memory.x)
//#
//# 0x0000_1000 is the physical address of QEMU's built-in Mask Boot ROM (MROM), which is
//# the hardware reset vector where the emulated RISC-V CPU executes its very first
//# instruction upon power-on or reset.
//#
//# When QEMU boots or resets, the CPU's Program Counter (PC) is initialized to 0x0000_1000
//# (not 0x8000_0000 yet). Inside that read-only ROM at 0x1000, QEMU places a tiny
//# 5-instruction bootloader alongside the Device Tree Blob (DTB) describing the virtual
//# hardware:
//# 1. Reads the hart (CPU core) ID into register a0 (csrr a0, mhartid).
//# 2. Loads the physical address of the Device Tree Blob (DTB) into register a1.
//# 3. Loads the entry address (0x8000_0000) into a register (e.g., t0).
//# 4. Jumps directly to 0x8000_0000 (jr t0), handing control over to your _start function!
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.init")]
#[unsafe(naked)]
pub unsafe extern "C" fn _start() -> ! {
    core::arch::naked_asm!(
        "la sp, _stack_top",
        "la t0, __bss_start",
        "la t1, __bss_end",
        "1:",
        "bgeu t0, t1, 2f",
        "sw zero, 0(t0)",
        "addi t0, t0, 4",
        "j 1b",
        "2:",
        "call {entry}",
        "j {exit}",
        entry = sym main,
        exit = sym qemu_exit,
    )
}

#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.init")]
pub extern "C" fn qemu_exit(code: i32) -> ! {
    //# SIFIVE_TEST_ADDR (0x0010_0000) is the memory-mapped base address of QEMU's simulated
    //# sifive_test ("SiFive Test Finisher") hardware device on the RISC-V virt board, which
    //# lets bare-metal guest code trigger a clean emulator exit or reboot with a specific 
    //# exit status code.
    //#
    //# How it works in QEMU (hw/misc/sifive_test.c)
    //# On a real microcontroller, there is no operating system to return an exit code to—halting
    //# the CPU just leaves the chip spinning in a wfi or j . loop forever. To make automated
    //# testing possible in QEMU without needing semihosting breakpoints, QEMU maps a 32-bit
    //#
    //# control register at 0x0010_0000 (VIRT_TEST):
    //# Values written to 0x0010_0000
    //# - 0x0000_5555 - FINISHER_PASS - Immediately terminates QEMU with host exit status 0
    //# - (code << 16) | 0x3333 - FINISHER_FAIL - mmediately terminates QEMU with host exit
    //# status code (1–255)
    //# - 0x0000_7777 - FINISHER_RESET - Resets the emulated RISC-V machine back to 0x1000
    const SIFIVE_TEST_ADDR: u32 = 0x0010_0000;
    const FINISHER_FAIL: u32 = 0x3333;
    const FINISHER_PASS: u32 = 0x5555;

    let val = if code == 0 {
        FINISHER_PASS
    } else {
        (((code as u16) as u32) << 16) | FINISHER_FAIL
    };

    unsafe {
        core::arch::asm!(
            "sw {val}, 0({addr})",
            addr = in(reg) SIFIVE_TEST_ADDR,
            val = in(reg) val,
            //# Type-checks as ! (never type): Allows qemu_exit(...) -> ! to return !
            //# without needing a dummy loop {} afterward.
            //#
            //# Eliminates dead epilogue code: Tells rustc/LLVM that control flow permanently
            //# ends at this asm! block, so the compiler omits stack-frame cleanup, ret, or
            //# any unreachable instructions after it.
            options(noreturn),
        );
    }
    //loop {}
}
