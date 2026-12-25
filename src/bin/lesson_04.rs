// SPDX-License-Identifier: GPL-3.0-or-later
// lesson_04: LCD に文字を表示する
#![no_std]
#![no_main]

use panic_halt as _;
use sea0004t::{Board, delay_ms, println};

#[arduino_hal::entry]
fn main() -> ! {
    let mut board = Board::new();

    while !board.lcd_init() {
        println!(board, "Could not init backpack. Check wiring.");
        delay_ms(50);
    }
    println!(board, "Backpack init'd.");

    board.lcd_print_at(0, 0, "HELLO WORLD");
    board.lcd_print_at(0, 1, "Push Button");
    while !board.button_pressed() {}
    board.lcd_print_at(0, 1, "Bye Bye       ");
    delay_ms(1000);
    board.lcd_clear();
    board.lcd_set_backlight(false);

    loop {}
}
