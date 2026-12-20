ENTRY(_start)

MEMORY
{
    # 0x80000000 is the standard starting address for main DRAM in QEMU's RISC-V virt board memory map.
    # 128M (128 MiB) is QEMU's default RAM allocation when you don't pass the -m flag.
    RAM : ORIGIN = 0x80000000, LENGTH = 128M
}

SECTIONS
{
    INCLUDE "init.x"

    /* core */
    INCLUDE "fmt.x"
    INCLUDE "hint.x"
    INCLUDE "iter.x"
    INCLUDE "option.x"
    INCLUDE "panic.x"
    INCLUDE "panicking.x"
    INCLUDE "ptr.x"
    INCLUDE "slice.x"
    INCLUDE "str.x"

    /* core_test */
    INCLUDE "test_lib.x"
    INCLUDE "main.x"

    .text : ALIGN(4)
    {
        *(.text .text.*)
    } > RAM

    .rodata : ALIGN(4)
    {
        *(.rodata .rodata.*)
    } > RAM

    .data : ALIGN(4)
    {
        *(.data .data.*)
    } > RAM

    .bss : ALIGN(4)
    {
        __bss_start = .;
        *(.bss .bss.*)
        # Legacy C / Assembly behavior: Historically, if a C file declared an uninitialized global
        # variable without extern (e.g., int counter;) across multiple .c files, older compilers 
        # emitted it into a special pseudo-section called COMMON rather than .bss so the linker
        # could merge duplicate tentative definitions instead of throwing a "multiple definition" error.
        #
        # Modern Rust & C (-fno-common): rustc (LLVM) and modern GCC/Clang (since GCC 10) place all
        # zero-initialized static variables directly into .bss or .bss.<name>, meaning Rust code itself
        # never generates COMMON symbols.
        #
        # Keeping *(COMMON) between __bss_start and __bss_end is standard defensive linker script
        # hygiene—if you ever link an external C static library or assembly file compiled with
        # -fcommon, its uninitialized globals get placed inside .bss and zeroed by your _start assembly
        # loop instead of being orphaned into a separate section.
        *(COMMON)
        __bss_end = .;
    } > RAM

    /* Place stack at top of first 1 MiB (0x80100000), 16-byte aligned */
    _stack_top = ORIGIN(RAM) + 1M;

    # /DISCARD/ is a special GNU ld / rust-lld linker script output section that completely strips
    # and throws away any matching input sections
    /DISCARD/ :
    {
        # .eh_frame (Exception Handling Frame) and .eh_frame_hdr store DWARF stack-unwinding tables used
        # on desktop operating systems for C++ exceptions, Rust panic = "unwind", and runtime backtraces.
        #
        # On bare-metal riscv32imc-unknown-none-elf, there is no OS unwinder (libunwind) and panics
        # abort (panic = "abort"), so stack-unwinding tables are dead weight that only bloat your binary
        # and waste RAM.
        #
        # Even with panic = "abort", LLVM still emits .eh_frame sections in object files by default
        # (used for debugger call-stack unwinding). Listing *(.eh_frame) and *(.eh_frame_hdr) inside
        # /DISCARD/ tells rust-lld to drop them cleanly instead of placing them into an unexpected
        # orphan section in RAM.
        *(.eh_frame)
        *(.eh_frame_hdr)
    }
}
