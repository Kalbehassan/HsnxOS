ENTRY(_start)

SECTIONS
{
    . = 0x40080000;
    .text : ALIGN(4K) { KEEP(*(.text.boot)) *(.text .text.*) }
    .rodata : ALIGN(4K) { *(.rodata .rodata.*) }
    .data : ALIGN(4K) { *(.data .data.*) }
    .data.rel.ro : ALIGN(4K) { *(.data.rel.ro .data.rel.ro.*) }
    .got : ALIGN(8) { *(.got .got.*) }
    .bss : ALIGN(4K) { __bss_start = .; *(.bss .bss.*) *(COMMON) __bss_end = .; }
    /DISCARD/ : { *(.comment) *(.gnu*) *(.note*) *(.eh_frame*) *(.ARM.exidx*) }
}
