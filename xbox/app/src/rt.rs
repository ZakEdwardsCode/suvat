//! What a C runtime would otherwise bring: memory, time, and the few symbols the compiler expects
use core::alloc::{GlobalAlloc, Layout};
use core::ffi::c_void;
windows_link::link!("api-ms-win-core-heap-l1-1-0.dll" "system" fn GetProcessHeap() -> *mut c_void);
windows_link::link!("api-ms-win-core-heap-l1-1-0.dll" "system" fn HeapAlloc(h: *mut c_void, f: u32, n: usize) -> *mut c_void);
windows_link::link!("api-ms-win-core-heap-l1-1-0.dll" "system" fn HeapFree(h: *mut c_void, f: u32, p: *mut c_void) -> i32);
windows_link::link!("api-ms-win-core-synch-l1-2-0.dll" "system" fn Sleep(ms: u32));
windows_link::link!("api-ms-win-core-sysinfo-l1-1-0.dll" "system" fn GetTickCount64() -> u64);
windows_link::link!("api-ms-win-core-processthreads-l1-1-0.dll" "system" fn ExitProcess(code: u32) -> !);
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

windows_link::link!("api-ms-win-core-processthreads-l1-1-0.dll" "system" fn CreateThread(a: *mut c_void, stack: usize, f: unsafe extern "system" fn(*mut c_void) -> u32, p: *mut c_void, flags: u32, id: *mut u32) -> *mut c_void);
windows_link::link!("api-ms-win-core-synch-l1-1-0.dll" "system" fn WaitForSingleObject(h: *mut c_void, ms: u32) -> u32);
windows_link::link!("api-ms-win-core-handle-l1-1-0.dll" "system" fn CloseHandle(h: *mut c_void) -> i32);
windows_link::link!("api-ms-win-core-file-l1-1-0.dll" "system" fn CreateFileW(p: *const u16, access: u32, share: u32, s: *mut c_void, how: u32, flags: u32, t: *mut c_void) -> *mut c_void);
windows_link::link!("api-ms-win-core-file-l1-1-0.dll" "system" fn WriteFile(h: *mut c_void, b: *const u8, n: u32, w: *mut u32, o: *mut c_void) -> i32);
windows_link::link!("api-ms-win-core-file-l1-1-0.dll" "system" fn ReadFile(h: *mut c_void, b: *mut u8, n: u32, r: *mut u32, o: *mut c_void) -> i32);
windows_link::link!("api-ms-win-core-errorhandling-l1-1-0.dll" "system" fn SetUnhandledExceptionFilter(f: unsafe extern "system" fn(*const *const Fault) -> i32) -> *mut c_void);
#[repr(C)]
struct Fault { code: u32, flags: u32, next: *const Fault, at: usize }
unsafe extern "system" fn fault(p: *const *const Fault) -> i32 { let f = &**p; crate::note(&alloc::format!("fault {:x} at {:x}, start at {:x}", f.code, f.at, crate::start as usize)); 0 }

/** Marks this thread the way the console insists on before an app may start (0x8001010E otherwise) */
pub fn init() -> i32 { unsafe { RoInitialize(1) } }
pub fn watch() { unsafe { SetUnhandledExceptionFilter(fault); } }
/** Runs something on a fresh thread and waits for it */
pub fn thread(f: unsafe extern "system" fn(*mut c_void) -> u32) { unsafe { let h = CreateThread(core::ptr::null_mut(), 0, f, core::ptr::null_mut(), 0, core::ptr::null_mut()); if !h.is_null() { WaitForSingleObject(h, u32::MAX); CloseHandle(h); } } }
fn wide(p: &str) -> alloc::vec::Vec<u16> { p.encode_utf16().chain([0]).collect() }
const NONE: *mut c_void = usize::MAX as *mut c_void;
/** Adds to a file (`fresh` starts it again) */
pub fn append(path: &str, text: &str, fresh: bool) { unsafe {
    let h = CreateFileW(wide(path).as_ptr(), if fresh { 0x4000_0000 } else { 4 }, 3, core::ptr::null_mut(), if fresh { 2 } else { 4 }, 0x80, core::ptr::null_mut());
    if h != NONE { let mut n = 0; WriteFile(h, text.as_ptr(), text.len() as u32, &mut n, core::ptr::null_mut()); CloseHandle(h); }
} }
pub fn read(path: &str) -> alloc::string::String { unsafe {
    let h = CreateFileW(wide(path).as_ptr(), 0x8000_0000, 3, core::ptr::null_mut(), 3, 0x80, core::ptr::null_mut());
    if h == NONE { return Default::default(); }
    let mut b = alloc::vec![0u8; 8192]; let mut n = 0; ReadFile(h, b.as_mut_ptr(), 8192, &mut n, core::ptr::null_mut()); CloseHandle(h); b.truncate(n as usize);
    alloc::string::String::from_utf8_lossy(&b).into_owned()
} }
pub fn sleep(ms: u32) { unsafe { Sleep(ms) } }
pub fn now() -> u64 { unsafe { GetTickCount64() } }
pub fn exit(code: u32) -> ! { unsafe { ExitProcess(code) } }

#[panic_handler]
fn panic(i: &core::panic::PanicInfo) -> ! { crate::note(&alloc::format!("panic {i}")); exit(0x5357) }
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
