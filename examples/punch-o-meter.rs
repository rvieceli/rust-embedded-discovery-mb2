#![no_main]
#![no_std]

use embedded_hal::delay::DelayNs;
use microbit::hal::Timer;
use microbit::hal::pac;
use microbit::hal::twim;
use rtt_target::rprintln;
use rtt_target::rtt_init_print;

use panic_rtt_target as _;

const THRESHOLD: i32 = 250;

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

    sensor.set_accel_scale(lsm303agr::AccelScale::G16).unwrap();

    let mut previous_x = 0;

    loop {
        while !sensor.accel_status().unwrap().xyz_new_data() {
            timer0.delay_ms(1u32);
        }
        let x = sensor.acceleration().unwrap().x_mg();

        if x > 0 && x - previous_x > THRESHOLD {
            // start reading
            loop {
                while !sensor.accel_status().unwrap().xyz_new_data() {
                    timer0.delay_ms(1u32);
                }

                let x = sensor.acceleration().unwrap().x_mg();

                // until acceleration drops
                if x < previous_x {
                    break;
                }

                previous_x = x
            }

            let max_acceleration_in_g = mg_to_g(previous_x);

            rprintln!("Maximum acceleration is {}g ", max_acceleration_in_g);
        } else {
            previous_x = x;
        }
    }
}

fn mg_to_g(mg: i32) -> f32 {
    mg as f32 / 1000.0
}
