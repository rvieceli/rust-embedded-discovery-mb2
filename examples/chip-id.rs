#![no_main]
#![no_std]

use embedded_hal::i2c::I2c;
use microbit::hal::twim;
use microbit::pac::twim0::frequency;
use panic_rtt_target as _;
use rtt_target::rprintln;

const ACCELEROMETER_ADDR: u8 = 0b0011001;
const MAGNETOMETER_ADDR: u8 = 0b0011110;

const ACCELEROMETER_ID_REG: u8 = 0x0f;
const MAGNETOMETER_ID_REG: u8 = 0x4f;

#[cortex_m_rt::entry]
fn main() -> ! {
    rtt_target::rtt_init_print!();

    let board = microbit::Board::take().unwrap();

    let mut i2c = twim::Twim::new(
        board.TWIM0,
        board.i2c_internal.into(),
        frequency::FREQUENCY_A::K100,
    );

    let mut acc = [0u8];
    let mut mag = [0u8];

    // first write the address + register onto the bus, then read chip's response
    i2c.write_read(ACCELEROMETER_ADDR, &[ACCELEROMETER_ID_REG], &mut acc)
        .unwrap();
    i2c.write_read(MAGNETOMETER_ADDR, &[MAGNETOMETER_ID_REG], &mut mag)
        .unwrap();

    rprintln!("The accelerometer chip's id is: {:#b}", acc[0]);
    rprintln!("The magnetometer chip's id is: {:#b}", mag[0]);

    loop {
        cortex_m::asm::wfi();
    }
}
