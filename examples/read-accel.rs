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

    let mut sensor = lsm303agr::Lsm303agr::new_with_i2c(i2c);

    sensor.init().unwrap();
    sensor
        .set_accel_mode_and_odr(
            &mut timer0,
            lsm303agr::AccelMode::HighResolution,
            lsm303agr::AccelOutputDataRate::Hz50,
        )
        .unwrap();

    loop {
        if sensor.accel_status().unwrap().xyz_new_data() {
            let (x, y, z) = sensor.acceleration().unwrap().xyz_mg();

            rprintln!("Acceleration: x {} y {} z {}", x, y, z);
        }
    }
}
