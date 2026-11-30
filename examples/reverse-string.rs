#![no_main]
#![no_std]

use core::fmt::Write;

use heapless::Vec;
use panic_rtt_target as _;

use microbit::hal::uarte;
// use rtt_target::rprintln;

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

    let mut buffer: Vec<u8, 32> = Vec::new();

    loop {
        buffer.clear();

        // take bytes til get enter
        loop {
            let byte = serial.read().unwrap();
            // rprintln!("Receiving {} = {}", byte, byte as char);

            if byte == b'\r' {
                break;
            }

            if buffer.push(byte).is_err() {
                write!(serial, "Couldn't push the item {}.\r\n", byte as char).unwrap();
                serial.flush().unwrap();
            }
        }

        if buffer.is_empty() {
            write!(serial, "No string to be reversed.\r\n").unwrap();
            serial.flush().unwrap();
        }

        buffer
            .iter()
            .rev()
            .chain(b"\r\n")
            .for_each(|byte| serial.write(*byte).unwrap());

        serial.flush().unwrap();
    }
}
