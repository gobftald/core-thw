.init : ALIGN(4)
{
    KEEP(*(.text.init))
    /* _start               #
     * size: 48
     */

    /* core_test::rt::qemu_exit         #
     * size: 46
     */
} > RAM
