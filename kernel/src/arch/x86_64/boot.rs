use core::arch::global_asm;

global_asm!(
    r#"
    .section .text.boot
    .global _start
_start:
    lea stack_top(%rip), %rsp
    call kmain
1:
    hlt
    jmp 1b

    .section .bss.stack
    .align 16
stack:
    .skip 65536
stack_top:
"#,
    options(att_syntax)
);
