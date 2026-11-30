#![no_main]
#![no_std]

use core::fmt::Write;

use embedded_hal::delay::DelayNs;
use heapless::Vec;
use microbit::hal::Timer;
use microbit::hal::pac;
use microbit::hal::twim;
use microbit::hal::uarte;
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

    let mut sensor = get_initialized_sensor(i2c, &mut timer0);
    let mut serial = get_serial(board.UARTE0, board.uart.into());

    let mut buffer: Vec<u8, 5> = Vec::new();

    send_help(&mut serial);

    loop {
        buffer.clear();

        // Read commands
        'read_command: loop {
            let byte = serial.read().unwrap();

            // break on enter
            if byte == b'\r' {
                break 'read_command;
            }

            // break when type too much
            if buffer.push(byte).is_err() {
                break 'read_command;
            }
        }

        let command = core::str::from_utf8(&buffer).unwrap();

        rprintln!("Command: {}", command);

        match command {
            "acc" => {
                while !sensor.accel_status().unwrap().xyz_new_data() {
                    timer0.delay_ms(1u32);
                }

                let (x, y, z) = sensor.acceleration().unwrap().xyz_mg();

                write!(serial, "Acceleration: x {} y {} z {}\r\n", x, y, z).unwrap();
                serial.flush().unwrap();
            }
            "mag" => {
                while !sensor.mag_status().unwrap().xyz_new_data() {
                    timer0.delay_ms(1u32);
                }

                let (x, y, z) = sensor.magnetic_field().unwrap().xyz_nt();

                write!(serial, "Magnetic field : x {} y {} z {}\r\n", x, y, z).unwrap();
                serial.flush().unwrap();
            }
            "help" => {
                send_help(&mut serial);
            }
            unknown => {
                write!(serial, "Unknown command: {unknown}.\r\n").unwrap();
                serial.flush().unwrap();
                send_help(&mut serial);
            }
        }
    }
}

fn send_help<T: uarte::Instance>(serial: &mut rustymicrobit::UartePort<T>) {
    let help = concat!(
        "This program interacts with Microbit v2 to get accelerometer and magnetometer data.",
        "\r\n",
        "* <acc + Enter> to get accelerometer data",
        "\r\n",
        "* <mag + Enter> to get magnetometer data",
        "\r\n",
        "* <help + Enter> to get help",
        "\r\n",
    );

    write!(serial, "{}", help).unwrap();
    serial.flush().unwrap();
}

fn get_serial<T: uarte::Instance>(uarte: T, pins: uarte::Pins) -> rustymicrobit::UartePort<T> {
    let serial = uarte::Uarte::new(
        uarte,
        pins,
        uarte::Parity::EXCLUDED,
        uarte::Baudrate::BAUD115200,
    );

    rustymicrobit::UartePort::new(serial)
}

fn get_initialized_sensor<I2C: embedded_hal::i2c::I2c, D: embedded_hal::delay::DelayNs>(
    i2c: I2C,
    timer: &mut D,
) -> lsm303agr::Lsm303agr<lsm303agr::interface::I2cInterface<I2C>, lsm303agr::mode::MagContinuous> {
    let mut sensor = lsm303agr::Lsm303agr::new_with_i2c(i2c);

    sensor.init().unwrap();
    sensor
        .set_accel_mode_and_odr(
            timer,
            lsm303agr::AccelMode::HighResolution,
            lsm303agr::AccelOutputDataRate::Hz50,
        )
        .unwrap();

    sensor
        .set_mag_mode_and_odr(
            timer,
            lsm303agr::MagMode::HighResolution,
            lsm303agr::MagOutputDataRate::Hz10,
        )
        .unwrap();

    sensor.into_mag_continuous().ok().unwrap()
}
