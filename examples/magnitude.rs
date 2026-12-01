#![no_main]
#![no_std]

use embedded_hal::delay::DelayNs;
use microbit::hal::Timer;
use microbit::hal::twim;
use microbit::pac::twim0::frequency;

use panic_rtt_target as _;
use rtt_target::{rprintln, rtt_init_print};

#[cortex_m_rt::entry]
fn main() -> ! {
    rtt_init_print!();
    rprintln!("CortexM works");

    let board = microbit::Board::take().unwrap();
    let mut timer0 = Timer::new(board.TIMER0);

    let i2c = twim::Twim::new(
        board.TWIM0,
        board.i2c_internal.into(),
        frequency::FREQUENCY_A::K100,
    );

    let mut sensor = lsm303agr::Lsm303agr::new_with_i2c(i2c);
    sensor.init().unwrap();

    sensor
        .set_mag_mode_and_odr(
            &mut timer0,
            lsm303agr::MagMode::HighResolution,
            lsm303agr::MagOutputDataRate::Hz10,
        )
        .unwrap();

    let mut sensor = sensor.into_mag_continuous().ok().unwrap();

    loop {
        while !sensor.mag_status().unwrap().xyz_new_data() {
            timer0.delay_ms(1);
        }

        let (x, y, z) = sensor.magnetic_field().unwrap().xyz_nt();
        let (x, y, z) = (x as f32, y as f32, z as f32);

        let magnitude = libm::sqrtf(x * x + y * y + z * z);

        rprintln!("{} mG", magnitude / 100.0);
    }
}
