#![no_main]
#![no_std]

use core::fmt::Write;
use microbit::hal::uarte;
use panic_rtt_target as _;

#[cortex_m_rt::entry]
fn main() -> ! {
    rtt_target::rtt_init_print!();

    let board = microbit::Board::take().unwrap();

    let mut serial = {
        let serial = uarte::Uarte::new(
            board.UARTE0,
            board.uart.into(),
            uarte::Parity::EXCLUDED,
            uarte::Baudrate::BAUD115200,
        );

        rustymicrobit::UartePort::new(serial)
    };

    // "The quick brown fox jumps over the lazy dog."
    //     .as_bytes()
    //     .iter()
    //     .for_each(|byte| serial.write(*byte).unwrap());
    write!(serial, "The quick brown fox jumps over the lazy dog.\r\n").unwrap();

    serial.flush().unwrap();

    loop {
        cortex_m::asm::wfi();
    }
}
