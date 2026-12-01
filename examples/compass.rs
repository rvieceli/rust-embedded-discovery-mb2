#![no_main]
#![no_std]

use embedded_hal::delay::DelayNs;
use microbit::display::blocking::Display;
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
    let mut display = Display::new(board.display_pins);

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

    let mut leds = [[0u8; 5]; 5];

    let indices = [
        (2, 0), // W
        (3, 0), // W-SW
        (3, 1), // SW
        (4, 1), // S-SW
        (4, 2), // S
        (4, 3), // S-SE
        (3, 3), // SE
        (3, 4), // E-SE
        (2, 4), // E
        (1, 4), // E-NE
        (1, 3), // NE
        (0, 3), // N-NE
        (0, 2), // N
        (0, 1), // N-NW
        (1, 1), // NW
        (1, 0), // W-NW
    ];

    loop {
        while !sensor.mag_status().unwrap().xyz_new_data() {
            timer0.delay_ms(1);
        }

        let (x, y) = {
            let mf = sensor.magnetic_field().unwrap();
            (mf.x_nt(), mf.y_nt())
        };

        // Return range: (-pi, pi) radians (-180deg to 180deg).
        let theta = libm::atan2f(y as f32, x as f32);
        // converts from (-pi, pi) to (-16, + 16)
        let segments = libm::floorf(16.0 * theta / core::f32::consts::PI) as i8;

        let index = match segments {
            ..=-15 | 15.. => 8, // East
            n @ 0.. => (n / 2) as usize,
            n => ((31 + n) / 2) as usize,
        };

        let (r, c) = indices[index];
        leds[r][c] = 255u8;
        display.show(&mut timer0, leds, 50);
        leds[r][c] = 0u8;
        display.show(&mut timer0, leds, 50);
    }
}
