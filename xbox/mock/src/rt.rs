//! What a C runtime would otherwise bring: memory, time, and the few symbols the compiler expects
use core::alloc::{GlobalAlloc, Layout};
use core::ffi::c_void;
windows_link::link!("kernel32.dll" "system" fn GetProcessHeap() -> *mut c_void);
windows_link::link!("kernel32.dll" "system" fn HeapAlloc(h: *mut c_void, f: u32, n: usize) -> *mut c_void);
windows_link::link!("kernel32.dll" "system" fn HeapFree(h: *mut c_void, f: u32, p: *mut c_void) -> i32);
windows_link::link!("kernel32.dll" "system" fn Sleep(ms: u32));
windows_link::link!("kernel32.dll" "system" fn GetTickCount64() -> u64);
windows_link::link!("kernel32.dll" "system" fn ExitProcess(code: u32) -> !);
windows_link::link!("api-ms-win-core-winrt-l1-1-0.dll" "system" fn RoInitialize(kind: i32) -> i32);

struct Heap;
unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        // the heap gives 16-byte alignment; anything wider keeps the real address just in front
        if l.align() <= 16 { return HeapAlloc(GetProcessHeap(), 0, l.size()) as *mut u8; }
        let p = HeapAlloc(GetProcessHeap(), 0, l.size() + l.align() + 8) as usize;
        if p == 0 { return core::ptr::null_mut(); }
        let a = (p + 8 + l.align() - 1) & !(l.align() - 1);
        *((a - 8) as *mut usize) = p;
        a as *mut u8
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let q = if l.align() <= 16 { p as usize } else { *((p as usize - 8) as *const usize) };
        HeapFree(GetProcessHeap(), 0, q as *mut c_void);
    }
}
#[global_allocator]
static HEAP: Heap = Heap;

pub fn init() { unsafe { RoInitialize(1); } }
pub fn sleep(ms: u32) { unsafe { Sleep(ms) } }
pub fn now() -> u64 { unsafe { GetTickCount64() } }
pub fn exit(code: u32) -> ! { unsafe { ExitProcess(code) } }

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { exit(0x5357) }
#[no_mangle]
static _fltused: i32 = 0;
#[no_mangle]
extern "C" fn __CxxFrameHandler3() -> i32 { 1 }

// Written in assembly: written in Rust, the compiler would turn each into a call to itself
core::arch::global_asm!(
    ".globl memcpy", "memcpy:", "mov rax, rcx", "push rsi", "push rdi", "mov rdi, rcx", "mov rsi, rdx", "mov rcx, r8", "rep movsb", "pop rdi", "pop rsi", "ret",
    ".globl memmove", "memmove:", "mov rax, rcx", "push rsi", "push rdi", "mov rdi, rcx", "mov rsi, rdx", "mov rcx, r8",
    "cmp rdi, rsi", "jbe 2f", "lea r9, [rsi + rcx]", "cmp rdi, r9", "jae 2f",
    "lea rdi, [rdi + rcx - 1]", "lea rsi, [rsi + rcx - 1]", "std", "rep movsb", "cld", "jmp 3f", "2:", "rep movsb", "3:", "pop rdi", "pop rsi", "ret",
    ".globl memset", "memset:", "mov r9, rcx", "push rdi", "mov rdi, rcx", "mov eax, edx", "mov rcx, r8", "rep stosb", "mov rax, r9", "pop rdi", "ret",
    ".globl memcmp", "memcmp:", "xor eax, eax", "test r8, r8", "je 5f", "4:", "movzx eax, byte ptr [rcx]", "movzx r9d, byte ptr [rdx]", "sub eax, r9d", "jne 5f", "inc rcx", "inc rdx", "dec r8", "jne 4b", "5:", "ret",
    // a big stack frame touches each page on its way down, as Windows needs; rax holds the size and keeps it
    ".globl __chkstk", "__chkstk:", "push rcx", "push rax", "lea rcx, [rsp + 24]", "cmp rax, 4096", "jb 7f", "6:", "sub rcx, 4096", "test byte ptr [rcx], 0", "sub rax, 4096", "cmp rax, 4096", "ja 6b", "7:", "sub rcx, rax", "test byte ptr [rcx], 0", "pop rax", "pop rcx", "ret",
);
