// SPDX-License-Identifier: GPL-3.0-or-later
// lesson_10: 可変抵抗の値を LCD に表示し、LED の明るさも変える
#![no_std]
#![no_main]

use panic_halt as _;
use sea0004t::{Board, delay_ms, lcd_printf, map, println};

#[arduino_hal::entry]
fn main() -> ! {
    let mut board = Board::new();
    board.pwm_init();

    while !board.lcd_init() {
        println!(board, "Could not init backpack. Check wiring.");
        delay_ms(50);
    }
    println!(board, "Backpack init'd.");

    board.lcd_print_at(0, 0, "Brightness check");

    loop {
        let adc = board.adc_pot();
        board.pwm_write(map(adc as i32, 0, 1023, 0, 255) as u8); // LED の明るさ

        let level = map(adc as i32, 0, 1023, 0, 10); // 表示は 0〜10
        delay_ms(100);
        board.lcd_print_at(0, 1, "    ");
        lcd_printf!(board, 0, 1, "{}", level);
    }
}
