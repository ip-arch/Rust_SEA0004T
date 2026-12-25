// SPDX-License-Identifier: GPL-3.0-or-later
// lesson_03: 可変抵抗で LED の明るさを変える (ADC と PWM)
#![no_std]
#![no_main]

use panic_halt as _;
use sea0004t::{Board, delay_ms, map, println};

#[arduino_hal::entry]
fn main() -> ! {
    let mut board = Board::new();
    board.pwm_init();
    println!(board, "start LOOP");

    loop {
        let adc = board.adc_pot(); // 0〜1023
        let duty = map(adc as i32, 0, 1023, 0, 255) as u8; // 0〜255
        board.pwm_write(duty);
        println!(board, "adc={} duty={}", adc, duty);
        delay_ms(100);
    }
}
