.section .text.boot
.global _start
_start:
    mrs x0, CurrentEL
    lsr x0, x0, #2
    cmp x0, #2
    b.ne el1_entry
    mrs x1, cptr_el2
    bic x1, x1, #(1 << 10)
    msr cptr_el2, x1
    isb
    mov x0, #0x3c5
    msr spsr_el2, x0
    adr x0, el1_entry
    msr elr_el2, x0
    eret
el1_entry:
    mov x0, #0x300000
    msr cpacr_el1, x0
    isb
    ldr x0, =__bss_start
    ldr x1, =__bss_end
1:
    cmp x0, x1
    b.ge 2f
    str xzr, [x0], #8
    b 1b
2:
    ldr x0, =_stack_top
    mov sp, x0
    adr x0, vectors
    msr vbar_el1, x0
    isb
    bl kmain
3:
    wfi
    b 3b

.section .bss
.align 12
_stack:
    .skip 1048576
.global _stack_top
_stack_top:
