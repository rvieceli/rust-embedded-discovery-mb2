#![no_main]
#![no_std]

use cortex_m_rt::entry;
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::{InputPin, OutputPin};
use microbit::Board;
use microbit::hal::gpio;
use microbit::hal::timer::Timer;
use rtt_target::rtt_init_print;

use panic_rtt_target as _;

#[entry]
fn main() -> ! {
    rtt_init_print!();

    let board = Board::take().unwrap();
    let mut timer = Timer::new(board.TIMER0);

    let mut button_a = board.buttons.button_a;
    let mut button_b = board.buttons.button_b;

    let mut row3 = board
        .display_pins
        .row3
        .into_push_pull_output(gpio::Level::Low);
    let _col3 = board
        .display_pins
        .col3
        .into_push_pull_output(gpio::Level::Low);

    loop {
        let on_pressed = button_a.is_low().unwrap();
        let off_pressed = button_b.is_low().unwrap();

        match (on_pressed, off_pressed) {
            (true, true) => (),
            (false, false) => (),
            (true, false) => row3.set_high().unwrap(),
            (false, true) => row3.set_low().unwrap(),
        }

        timer.delay_ms(10);
    }
}
