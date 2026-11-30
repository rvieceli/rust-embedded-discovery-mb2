#![no_main]
#![no_std]

#[cortex_m_rt::entry]
fn main() -> ! {
    rustymicrobit::init_registers();

    unsafe {
        const PORT_P0_OUT: u32 = 0x50000504;

        // turn on the top row
        *(PORT_P0_OUT as *mut u32) |= 1 << 21;

        // turn om the bottom row
        *(PORT_P0_OUT as *mut u32) |= 1 << 19;

        // turn off the top row
        *(PORT_P0_OUT as *mut u32) &= !(1 << 21);

        // turn off the bottom row
        *(PORT_P0_OUT as *mut u32) &= !(1 << 19);
    }

    loop {
        core::hint::spin_loop();
    }
}
