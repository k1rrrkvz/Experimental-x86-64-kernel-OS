use core::arch::global_asm;
use core::ptr;

use crate::arch::x86_64::{paging, serial};
use crate::limine;
use crate::memory;

const USER_CODE_VA: u64 = 0x0000_0000_0040_0000;
const USER_STACK_VA: u64 = 0x0000_0000_0080_0000;
const PAGE_SIZE: u64 = 4096;

extern "C" {
    static user_shell_start: u8;
    static user_shell_end: u8;
}

global_asm!(r#"
.section .text.user, "ax"
.global user_shell_start
.global user_shell_end

user_shell_start:
    lea rbx, [rip + line_buf]

shell_loop:
    mov rax, 4
    lea rdi, [rip + prompt]
    mov rsi, prompt_len
    syscall

    xor rcx, rcx
read_char:
    mov rax, 5
    lea rdi, [rbx + rcx]
    mov rsi, 1
    syscall
    cmp rax, 1
    jne read_char
    mov al, byte ptr [rbx + rcx]
    cmp al, 10
    je line_done
    cmp al, 13
    je line_done
    cmp al, 8
    je backspace
    cmp al, 127
    je backspace
    cmp rcx, 127
    jae read_char
    inc rcx
    jmp read_char

backspace:
    cmp rcx, 0
    je read_char
    dec rcx
    jmp read_char

line_done:
    mov byte ptr [rbx + rcx], 0

skip_ws:
    mov al, byte ptr [rbx]
    cmp al, ' '
    jne check_cmd
    inc rbx
    jmp skip_ws

check_cmd:
    mov al, byte ptr [rbx]
    cmp al, 'l'
    jne check_cat
    mov al, byte ptr [rbx + 1]
    cmp al, 's'
    jne unknown_cmd
    lea rdx, [rbx + 2]
    mov al, byte ptr [rdx]
    cmp al, 0
    je ls_root
    cmp al, ' '
    jne unknown_cmd
    mov rbx, rdx
skip_ls_sp:
    mov al, byte ptr [rbx]
    cmp al, ' '
    jne ls_arg
    inc rbx
    jmp skip_ls_sp
ls_arg:
    mov rdi, rbx
    call strlen
    mov rsi, rax
    mov rax, 2
    syscall
    jmp shell_loop

ls_root:
    lea rdi, [rip + root]
    mov rsi, 1
    mov rax, 2
    syscall
    jmp shell_loop

check_cat:
    mov al, byte ptr [rbx]
    cmp al, 'c'
    jne unknown_cmd
    mov al, byte ptr [rbx + 1]
    cmp al, 'a'
    jne unknown_cmd
    mov al, byte ptr [rbx + 2]
    cmp al, 't'
    jne unknown_cmd
    mov al, byte ptr [rbx + 3]
    cmp al, ' '
    jne unknown_cmd
    lea rbx, [rbx + 3]
skip_cat_sp:
    mov al, byte ptr [rbx]
    cmp al, ' '
    jne cat_arg
    inc rbx
    jmp skip_cat_sp
cat_arg:
    mov al, byte ptr [rbx]
    cmp al, 0
    je cat_usage
    mov rdi, rbx
    call strlen
    mov rsi, rax
    mov rax, 3
    syscall
    jmp shell_loop

cat_usage:
    mov rax, 4
    lea rdi, [rip + usage]
    mov rsi, usage_len
    syscall
    jmp shell_loop

unknown_cmd:
    mov rax, 4
    lea rdi, [rip + unknown_msg]
    mov rsi, unknown_msg_len
    syscall
    jmp shell_loop

strlen:
    xor rax, rax
len_loop:
    cmp byte ptr [rdi + rax], 0
    je len_done
    inc rax
    jmp len_loop
len_done:
    ret

prompt:
    .ascii "ushell> "
prompt_len = . - prompt

usage:
    .ascii "cat <path>\n"
usage_len = . - usage

unknown_msg:
    .ascii "?\n"
unknown_msg_len = . - unknown_msg

root:
    .ascii "/"

    .align 8
line_buf:
    .zero 128

user_shell_end:
"#);

pub fn enter_user_mode() -> ! {
    let hhdm = limine::hhdm_offset().unwrap_or(0);

    let code_phys = memory::alloc_frame().expect("user code frame");
    paging::map_user_page(USER_CODE_VA, code_phys).expect("map user code");
    let code_len = core::ptr::addr_of!(user_shell_end) as usize
        - core::ptr::addr_of!(user_shell_start) as usize;
    unsafe {
        let src = core::ptr::addr_of!(user_shell_start) as *const u8;
        let dst = (hhdm + code_phys) as *mut u8;
        ptr::copy_nonoverlapping(src, dst, code_len);
    }

    let stack_phys = memory::alloc_frame().expect("user stack frame");
    paging::map_user_page(USER_STACK_VA, stack_phys).expect("map user stack");
    let user_stack_top = USER_STACK_VA + PAGE_SIZE;

    serial::write_str("user: enter ring3\n");

    let user_cs: u64 = 6 * 8 + 3;
    let user_ss: u64 = 5 * 8 + 3;
    let user_rip: u64 = USER_CODE_VA;
    let rflags: u64 = 0x202;

    unsafe {
        core::arch::asm!(
            "push {0}",
            "push {1}",
            "push {2}",
            "push {3}",
            "push {4}",
            "iretq",
            in(reg) user_ss,
            in(reg) user_stack_top,
            in(reg) rflags,
            in(reg) user_cs,
            in(reg) user_rip,
            options(noreturn)
        );
    }
}
