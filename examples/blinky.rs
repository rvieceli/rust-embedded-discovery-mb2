#![no_main]
#![no_std]

use cortex_m_rt::entry;
use embedded_hal::{delay::DelayNs, digital::OutputPin};
use nrf52833_hal::{gpio, pac, timer};
use panic_halt as _;

#[entry]
fn main() -> ! {
    let peripherals = pac::Peripherals::take().unwrap();

    let p0 = gpio::p0::Parts::new(peripherals.P0);
    let _col3 = p0.p0_31.into_push_pull_output(gpio::Level::Low);
    let mut row3 = p0.p0_15.into_push_pull_output(gpio::Level::High);

    let mut timer0 = timer::Timer::new(peripherals.TIMER0);

    loop {
        timer0.delay_ms(500);
        row3.set_high().unwrap();
        timer0.delay_ms(500);
        row3.set_low().unwrap();
    }
}
