// SPDX-License-Identifier: GPL-3.0-or-later
// lesson_02: ボタンで LED を点ける
#![no_std]
#![no_main]

use panic_halt as _;
use sea0004t::{Board, delay_ms};

#[arduino_hal::entry]
fn main() -> ! {
    let mut board = Board::new();

    loop {
        // ボタンを押している間だけ LED が点く
        let pressed = board.button_pressed();
        board.led_write(pressed);
        delay_ms(100);
    }
}
