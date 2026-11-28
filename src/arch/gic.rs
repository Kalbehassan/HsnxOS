const GIC_DIST: usize = 0x0800_0000;
const GIC_CPU: usize = 0x0801_0000;

pub struct Gic;
pub static GIC: Gic = Gic;
impl Gic {
    pub fn init(&self) {
        unsafe {
            core::ptr::write_volatile((GIC_DIST + 0) as *mut u32, 1);
            core::ptr::write_volatile((GIC_CPU + 0) as *mut u32, 1);
            core::ptr::write_volatile((GIC_CPU + 4) as *mut u32, 0xff);
        }
    }
    pub fn is_present(&self) -> bool {
        true
    }
    pub fn enable_timer(&self) {
        unsafe {
            core::ptr::write_volatile((GIC_DIST + 0x100) as *mut u32, 1 << 1);
        }
    }
}
