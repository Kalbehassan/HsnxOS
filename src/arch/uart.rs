const UART_BASE: usize = 0x0900_0000;
const DR: usize = UART_BASE;
const FR: usize = UART_BASE + 0x18;
const IBRD: usize = UART_BASE + 0x24;
const FBRD: usize = UART_BASE + 0x28;
const LCRH: usize = UART_BASE + 0x2c;
const CR: usize = UART_BASE + 0x30;

pub struct Uart;
pub static UART: Uart = Uart;
impl Uart {
    pub fn init(&self) {
        unsafe {
            core::ptr::write_volatile(CR as *mut u32, 0);
            core::ptr::write_volatile(LCRH as *mut u32, 0x70);
            core::ptr::write_volatile(IBRD as *mut u32, 1);
            core::ptr::write_volatile(FBRD as *mut u32, 40);
            core::ptr::write_volatile(CR as *mut u32, 0x301);
        }
    }
    pub fn is_present(&self) -> bool {
        true
    }
    pub fn putc(&self, c: u8) {
        unsafe {
            while core::ptr::read_volatile(FR as *const u32) & (1 << 5) != 0 {}
            core::ptr::write_volatile(DR as *mut u32, c as u32);
        }
    }
    pub fn puts(&self, s: &str) {
        for b in s.bytes() {
            if b == b'\n' {
                self.putc(b'\r');
            }
            self.putc(b);
        }
    }
    pub fn getc(&self) -> Option<u8> {
        unsafe {
            if core::ptr::read_volatile(FR as *const u32) & (1 << 4) != 0 {
                None
            } else {
                Some(core::ptr::read_volatile(DR as *const u32) as u8)
            }
        }
    }
}
