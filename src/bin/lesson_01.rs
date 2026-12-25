// SPDX-License-Identifier: GPL-3.0-or-later
// lesson_01: LED を 1 秒ごとに点滅させる
#![no_std]
#![no_main]

use panic_halt as _;
use sea0004t::{Board, delay_ms};

#[arduino_hal::entry]
fn main() -> ! {
    let mut board = Board::new();

    loop {
        board.led_on();
        delay_ms(1000);
        board.led_off();
        delay_ms(1000);
    }
}
