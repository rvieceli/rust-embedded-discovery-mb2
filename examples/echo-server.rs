#![no_main]
#![no_std]

use panic_rtt_target as _;

use microbit::hal::uarte;
use rtt_target::rprintln;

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

    loop {
        let byte = serial.read().unwrap();

        rprintln!("{}", byte as char);

        serial.write(byte).unwrap();
        serial.flush().unwrap();
    }
}
