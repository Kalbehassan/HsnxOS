.section .text.vectors, "ax"
.balign 0x800
.global vectors
vectors:
    b el1_sync
    .balign 0x80
    b el1_irq
    .balign 0x80
    b el1_fiq
    .balign 0x80
    b el1_serror

    .balign 0x80
    b el1_sync
    .balign 0x80
    b el1_irq
    .balign 0x80
    b el1_fiq
    .balign 0x80
    b el1_serror

    .balign 0x80
    b el1_sync
    .balign 0x80
    b el1_irq
    .balign 0x80
    b el1_fiq
    .balign 0x80
    b el1_serror

    .balign 0x80
    b el1_sync
    .balign 0x80
    b el1_irq
    .balign 0x80
    b el1_fiq
    .balign 0x80
    b el1_serror

.macro save_full_frame
    sub sp, sp, #272
    stp x0, x1, [sp, #0]
    stp x2, x3, [sp, #16]
    stp x4, x5, [sp, #32]
    stp x6, x7, [sp, #48]
    stp x8, x9, [sp, #64]
    stp x10, x11, [sp, #80]
    stp x12, x13, [sp, #96]
    stp x14, x15, [sp, #112]
    stp x16, x17, [sp, #128]
    stp x18, x19, [sp, #144]
    stp x20, x21, [sp, #160]
    stp x22, x23, [sp, #176]
    stp x24, x25, [sp, #192]
    stp x26, x27, [sp, #208]
    stp x28, x29, [sp, #224]
    str x30, [sp, #240]
    mrs x9, sp_el0
    str x9, [sp, #248]
    mrs x9, elr_el1
    str x9, [sp, #256]
    mrs x9, spsr_el1
    str x9, [sp, #264]
.endm

.macro restore_full_frame
    ldr x9, [sp, #248]
    msr sp_el0, x9
    ldr x9, [sp, #256]
    msr elr_el1, x9
    ldr x9, [sp, #264]
    msr spsr_el1, x9
    ldp x0, x1, [sp, #0]
    ldp x2, x3, [sp, #16]
    ldp x4, x5, [sp, #32]
    ldp x6, x7, [sp, #48]
    ldp x8, x9, [sp, #64]
    ldp x10, x11, [sp, #80]
    ldp x12, x13, [sp, #96]
    ldp x14, x15, [sp, #112]
    ldp x16, x17, [sp, #128]
    ldp x18, x19, [sp, #144]
    ldp x20, x21, [sp, #160]
    ldp x22, x23, [sp, #176]
    ldp x24, x25, [sp, #192]
    ldp x26, x27, [sp, #208]
    ldp x28, x29, [sp, #224]
    ldr x30, [sp, #240]
    add sp, sp, #272
.endm

el1_sync:
    save_full_frame
    mov x0, sp
    bl sync_handler
    restore_full_frame
    eret
el1_irq:
    save_full_frame
    mov x0, sp
    bl irq_handler
    restore_full_frame
    eret
el1_fiq:
    save_full_frame
    mov x0, sp
    bl fiq_handler
    restore_full_frame
    eret
el1_serror:
    save_full_frame
    mov x0, sp
    bl serror_handler
    restore_full_frame
    eret
