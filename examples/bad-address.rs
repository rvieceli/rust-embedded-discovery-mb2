#![no_main]
#![no_std]

use core::ptr;

#[cortex_m_rt::entry]
fn main() -> ! {
    rustymicrobit::init_registers();

    unsafe {
        ptr::read_volatile(0x5000_A784 as *const u32);
    }

    loop {
        core::hint::spin_loop();
    }
}
