#![no_main]
#![no_std]

use cortex_m_rt::entry;

use embedded_hal::{delay::DelayNs, digital::OutputPin};
use microbit::hal::{gpio, timer};
use panic_halt as _;

#[entry]
fn main() -> ! {
    let board = microbit::Board::take().unwrap();

    let _col2 = board
        .display_pins
        .col2
        .into_push_pull_output(gpio::Level::Low);

    let mut row2 = board
        .display_pins
        .row2
        .into_push_pull_output(gpio::Level::High);

    let mut timer0 = timer::Timer::new(board.TIMER0);

    loop {
        timer0.delay_ms(500);
        row2.set_high().unwrap();
        timer0.delay_ms(500);
        row2.set_low().unwrap();
    }
}
