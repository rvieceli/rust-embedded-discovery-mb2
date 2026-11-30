#![no_main]
#![no_std]

use embedded_hal::delay::DelayNs;
use embedded_hal::digital::InputPin;
use embedded_hal::digital::OutputPin;
use microbit::Board;
use microbit::hal::Timer;
use microbit::hal::gpio;
use panic_rtt_target as _;
use rtt_target::rtt_init_print;

const ON_TICKS: u16 = 25;
const OFF_TICKS: u16 = 75;

#[derive(Clone, Copy)]
enum Light {
    Lit(u16),
    Unlit(u16),
}

impl Light {
    fn flip(self) -> Self {
        match self {
            Light::Lit(_) => Light::Unlit(OFF_TICKS),
            Light::Unlit(_) => Light::Lit(ON_TICKS),
        }
    }

    fn tick_down(self) -> Self {
        match self {
            Light::Lit(ticks) => Light::Lit(ticks.max(1) - 1),
            Light::Unlit(ticks) => Light::Unlit(ticks.max(1) - 1),
        }
    }
}

#[derive(Clone, Copy)]
enum Indicator {
    Off,
    Blinking(Light),
}

#[cortex_m_rt::entry]
fn main() -> ! {
    rtt_init_print!();

    let board = Board::take().unwrap();
    let mut timer = Timer::new(board.TIMER0);

    let mut button_a = board.buttons.button_a;

    let mut row3 = board
        .display_pins
        .row3
        .into_push_pull_output(gpio::Level::Low);
    let _col3 = board
        .display_pins
        .col3
        .into_push_pull_output(gpio::Level::Low);

    let mut state = Indicator::Off;

    loop {
        let button_pressed = button_a.is_low().unwrap();

        match (button_pressed, state) {
            (true, Indicator::Off) => {
                row3.set_high().unwrap();
                state = Indicator::Blinking(Light::Lit(ON_TICKS))
            }
            (true, Indicator::Blinking(light)) => match light {
                Light::Lit(0) | Light::Unlit(0) => {
                    let light = light.flip();

                    match light {
                        Light::Lit(_) => row3.set_high().unwrap(),
                        Light::Unlit(_) => row3.set_low().unwrap(),
                    }

                    state = Indicator::Blinking(light);
                }
                Light::Lit(_) | Light::Unlit(_) => {
                    state = Indicator::Blinking(light.tick_down());
                }
            },
            (false, _) => {
                row3.set_low().unwrap();
                state = Indicator::Off
            }
        }

        timer.delay_ms(10);
    }
}
