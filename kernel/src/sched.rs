use core::arch::asm;
use core::ptr;

const MAX_TASKS: usize = 4;
const KERNEL_CS: u64 = 1 * 8;
const RFLAGS_IF: u64 = 0x202;

#[derive(Clone, Copy, PartialEq)]
enum TaskState {
    Empty,
    Ready,
    Running,
}

#[derive(Clone, Copy)]
struct Task {
    rsp: u64,
    state: TaskState,
}

const EMPTY_TASK: Task = Task {
    rsp: 0,
    state: TaskState::Empty,
};

static mut TASKS: [Task; MAX_TASKS] = [EMPTY_TASK; MAX_TASKS];
static mut CURRENT: usize = 0;
static mut TASK_COUNT: usize = 0;
static mut INITIALIZED: bool = false;
static mut ENABLED: bool = false;
static mut SWITCHING: bool = false;

const IDLE_STACK_SIZE: usize = 4096 * 4;
static mut IDLE_STACK: [u8; IDLE_STACK_SIZE] = [0; IDLE_STACK_SIZE];

extern "C" fn idle_task() -> ! {
    loop {
        unsafe { asm!("hlt", options(nomem, nostack, preserves_flags)); }
    }
}

pub fn init() {
    unsafe {
        TASKS = [EMPTY_TASK; MAX_TASKS];
        CURRENT = 0;
        TASK_COUNT = 1;
        TASKS[0] = Task {
            rsp: 0,
            state: TaskState::Running,
        };

        let idle_rsp = build_stack(idle_task, ptr::addr_of_mut!(IDLE_STACK));
        TASKS[1] = Task {
            rsp: idle_rsp,
            state: TaskState::Ready,
        };
        TASK_COUNT = 2;
        INITIALIZED = true;
        ENABLED = false;
        SWITCHING = false;
    }
}

pub fn enable() {
    unsafe {
        ENABLED = true;
    }
}

pub fn set_switching(enabled: bool) {
    unsafe {
        SWITCHING = enabled;
    }
}

#[no_mangle]
pub extern "C" fn sched_on_tick(current_rsp: u64) -> u64 {
    unsafe {
        if !INITIALIZED || !ENABLED || !SWITCHING {
            return current_rsp;
        }

        let current = CURRENT;
        TASKS[current].rsp = current_rsp;
        if TASKS[current].state == TaskState::Running {
            TASKS[current].state = TaskState::Ready;
        }

        let mut next = current;
        for _ in 0..TASK_COUNT {
            next = (next + 1) % TASK_COUNT;
            if TASKS[next].state == TaskState::Ready {
                break;
            }
        }

        TASKS[next].state = TaskState::Running;
        CURRENT = next;
        TASKS[next].rsp
    }
}

unsafe fn push_stack(sp: &mut u64, value: u64) {
    *sp -= 8;
    (*sp as *mut u64).write(value);
}

unsafe fn build_stack(entry: extern "C" fn() -> !, stack: *mut [u8]) -> u64 {
    let stack = &mut *stack;
    let mut sp = stack.as_mut_ptr() as u64 + stack.len() as u64;
    sp &= !0xFu64;

    push_stack(&mut sp, RFLAGS_IF);
    push_stack(&mut sp, KERNEL_CS);
    push_stack(&mut sp, entry as u64);

    push_stack(&mut sp, 0); // rax
    push_stack(&mut sp, 0); // rbx
    push_stack(&mut sp, 0); // rcx
    push_stack(&mut sp, 0); // rdx
    push_stack(&mut sp, 0); // rsi
    push_stack(&mut sp, 0); // rdi
    push_stack(&mut sp, 0); // rbp
    push_stack(&mut sp, 0); // r8
    push_stack(&mut sp, 0); // r9
    push_stack(&mut sp, 0); // r10
    push_stack(&mut sp, 0); // r11
    push_stack(&mut sp, 0); // r12
    push_stack(&mut sp, 0); // r13
    push_stack(&mut sp, 0); // r14
    push_stack(&mut sp, 0); // r15

    sp
}
