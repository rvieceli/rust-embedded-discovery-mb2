#![no_main]
#![no_std]

use panic_rtt_target as _;
use rtt_target::{rprintln, rtt_init_print};

use microbit::hal::gpiote;
use microbit::pac;
use microbit::pac::interrupt;

#[interrupt]
fn GPIOTE() {
    rprintln!("Triggered");
    panic!();
}

#[cortex_m_rt::entry]
fn main() -> ! {
    rtt_init_print!();
    rprintln!("CortexM works");

    let board = microbit::Board::take().unwrap();
    let button_a = board.buttons.button_a.into_floating_input();

    let gpiote = gpiote::Gpiote::new(board.GPIOTE);
    let channel = gpiote.channel0();

    channel
        .input_pin(&button_a.degrade())
        // .hi_to_lo()
        .lo_to_hi()
        .enable_interrupt();

    channel.reset_events();

    unsafe { pac::NVIC::unmask(pac::Interrupt::GPIOTE) };
    pac::NVIC::unpend(pac::Interrupt::GPIOTE);

    loop {
        cortex_m::asm::wfi();
    }
}
