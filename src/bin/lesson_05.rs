// SPDX-License-Identifier: GPL-3.0-or-later
// lesson_05: 土壌水分センサの値を表示する
#![no_std]
#![no_main]

use panic_halt as _;
use sea0004t::{Board, delay_ms, lcd_printf, println};

#[arduino_hal::entry]
fn main() -> ! {
    let mut board = Board::new();

    while !board.lcd_init() {
        println!(board, "Could not init backpack. Check wiring.");
        delay_ms(50);
    }
    println!(board, "Backpack init'd.");

    loop {
        let value = board.adc_moisture();
        println!(board, "sensor1 = {}", value);

        board.lcd_clear();
        lcd_printf!(board, 0, 0, "A3:{}", value);

        delay_ms(1000);
    }
}
