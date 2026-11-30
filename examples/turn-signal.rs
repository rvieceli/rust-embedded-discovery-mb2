#![no_main]
#![no_std]

use embedded_hal::delay::DelayNs;
use embedded_hal::digital::InputPin;
use microbit::Board;
use microbit::display::blocking::Display;
use microbit::hal::Timer;
use panic_rtt_target as _;
use rtt_target::rtt_init_print;

const LEFT_SIGNAL: [[u8; 5]; 5] = [
    [0, 0, 1, 0, 0],
    [0, 1, 0, 0, 0],
    [1, 1, 1, 1, 1],
    [0, 1, 0, 0, 0],
    [0, 0, 1, 0, 0],
];

const RIGHT_SIGNAL: [[u8; 5]; 5] = [
    [0, 0, 1, 0, 0],
    [0, 0, 0, 1, 0],
    [1, 1, 1, 1, 1],
    [0, 0, 0, 1, 0],
    [0, 0, 1, 0, 0],
];

const WARNING_SIGNAL: [[u8; 5]; 5] = [
    [1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1],
];

const DELAY_MS: u32 = 250;

#[cortex_m_rt::entry]
fn main() -> ! {
    rtt_init_print!();

    let board = Board::take().unwrap();
    let mut timer = Timer::new(board.TIMER0);

    let mut display = Display::new(board.display_pins);

    let mut button_a = board.buttons.button_a;
    let mut button_b = board.buttons.button_b;

    loop {
        let left_pressed = button_a.is_low().unwrap();
        let right_pressed = button_b.is_low().unwrap();

        match (left_pressed, right_pressed) {
            (true, true) => display.show(&mut timer, WARNING_SIGNAL, DELAY_MS),
            (true, false) => display.show(&mut timer, LEFT_SIGNAL, DELAY_MS),
            (false, true) => display.show(&mut timer, RIGHT_SIGNAL, DELAY_MS),
            (false, false) => (),
        }

        timer.delay_ms(DELAY_MS);
    }
}
