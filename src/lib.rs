#![no_std]

use microbit::hal::{self, pac};
use panic_rtt_target as _;

use microbit::hal::uarte;

pub fn init_registers() -> (
    &'static pac::p0::RegisterBlock,
    &'static pac::p1::RegisterBlock,
) {
    let device_peripherals = pac::Peripherals::take().unwrap();

    let port0 = hal::gpio::p0::Parts::new(device_peripherals.P0);
    let port1 = hal::gpio::p1::Parts::new(device_peripherals.P1);
    let _display_pins = microbit::display_pins!(port0, port1);

    (unsafe { &*pac::P0::ptr() }, unsafe { &*pac::P1::ptr() })
}

pub struct UartePort<T: uarte::Instance>(uarte::UarteTx<T>, uarte::UarteRx<T>);

impl<T: uarte::Instance> UartePort<T> {
    pub fn new(serial: uarte::Uarte<T>) -> UartePort<T> {
        let tx_buf = cortex_m::singleton!(TX_BUF: [u8; 1] = [0u8; 1]).unwrap();
        let rx_buf = cortex_m::singleton!(RX_BUF: [u8; 1] = [0u8; 1]).unwrap();

        let (tx, rx) = serial.split(tx_buf, rx_buf).unwrap();

        UartePort(tx, rx)
    }
}

impl<T: uarte::Instance> core::fmt::Write for UartePort<T> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.0.write_str(s)
    }
}

impl<T: uarte::Instance> UartePort<T> {
    pub fn write(&mut self, b: u8) -> Result<(), uarte::Error> {
        let _ = embedded_io::Write::write(&mut self.0, &[b]);
        Ok(())
    }

    pub fn flush(&mut self) -> Result<(), uarte::Error> {
        embedded_io::Write::flush(&mut self.0)
    }

    pub fn read(&mut self) -> Result<u8, uarte::Error> {
        let mut buf = [0_u8; 1];
        let _ = embedded_io::Read::read(&mut self.1, &mut buf);
        Ok(buf[0])
    }
}
