#![no_main]
#![no_std]

use cortex_m_rt::entry;

use embedded_hal::delay::DelayNs;
use microbit::{board::Board, display::blocking::Display, hal::Timer};

use panic_halt as _;

#[entry]
fn main() -> ! {
    let board = Board::take().unwrap();
    let mut timer = Timer::new(board.TIMER0);
    let mut display = Display::new(board.display_pins);
    let mut light_it_all = [
        [1, 0, 0, 0, 0],
        [0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0],
    ];

    let mut col = 0;
    let mut row = 0;

    loop {
        display.show(&mut timer, light_it_all, 20);
        light_it_all[row][col] = 0;

        if col == 4 && row < 4 {
            row += 1;
        } else if row == 0 {
            col += 1;
        } else if row == 4 && col > 0 {
            col -= 1
        } else if col == 0 {
            row -= 1;
        }

        light_it_all[row][col] = 1;
    }
}
