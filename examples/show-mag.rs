#![no_main]
#![no_std]

use microbit::hal::Timer;
use microbit::hal::pac;
use microbit::hal::twim;
use rtt_target::rprintln;
use rtt_target::rtt_init_print;

use panic_rtt_target as _;

#[cortex_m_rt::entry]
fn main() -> ! {
    rtt_init_print!();

    let board = microbit::Board::take().unwrap();

    let mut timer0 = Timer::new(board.TIMER0);
    let i2c = twim::Twim::new(
        board.TWIM0,
        board.i2c_internal.into(),
        pac::twim0::frequency::FREQUENCY_A::K100,
    );

    rprintln!("Board initialized");

    let mut sensor = lsm303agr::Lsm303agr::new_with_i2c(i2c);

    sensor.init().unwrap();

    rprintln!("Sensor initialized");

    sensor
        .set_mag_mode_and_odr(
            &mut timer0,
            lsm303agr::MagMode::HighResolution,
            lsm303agr::MagOutputDataRate::Hz10,
        )
        .unwrap();

    let mut sensor = sensor.into_mag_continuous().ok().unwrap();

    rprintln!("Setup completed");

    loop {
        if sensor.mag_status().unwrap().xyz_new_data() {
            let (x, y, z) = sensor.magnetic_field().unwrap().xyz_nt();

            rprintln!("Magnetic field: x {} y {} z {}", x, y, z);
        }
    }
}
