#![no_std]
use core::ffi::c_char;
use core::panic::PanicInfo;

unsafe extern "C" {
    fn draw_text(x: i32, y: i32, text: *const c_char);
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_draw_hello() {
    // null-terminated static string
    static TEXT: &[u8] = b"howdy from rust!\0";

    unsafe {
        draw_text(64, 64, TEXT.as_ptr().cast());
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
