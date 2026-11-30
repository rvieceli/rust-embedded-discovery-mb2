#![no_main]
#![no_std]

#[cortex_m_rt::entry]
fn main() -> ! {
    let (p0, _p1) = rustymicrobit::init_registers();

    // turn on top LED row
    p0.out.modify(|_, w| w.pin21().set_bit());

    // turn on bottom LED row
    p0.out.modify(|_, w| w.pin19().set_bit());

    // turn off top LED row
    p0.out.modify(|_, w| w.pin21().clear_bit());

    // turn off bottom LED row
    p0.out.modify(|_, w| w.pin19().clear_bit());

    loop {
        core::hint::spin_loop();
    }
}
