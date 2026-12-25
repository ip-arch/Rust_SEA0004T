// SPDX-License-Identifier: GPL-3.0-or-later
// lesson_02_1: ボタンで LED を切り替える (チャタリング対策)
#![no_std]
#![no_main]

use panic_halt as _;
use sea0004t::{Board, delay_ms};

const DEBOUNCE: u32 = 10;

/// ボタンの状態が安定するまで待ってから返す (チャタリング対策)
#[allow(dead_code)]
fn key_value(board: &Board) -> bool {
    let mut cur = board.button_pressed();
    loop {
        let prev = cur;
        delay_ms(DEBOUNCE);
        cur = board.button_pressed();
        if prev == cur {
            return cur;
        }
    }
}

#[arduino_hal::entry]
fn main() -> ! {
    let mut board = Board::new();
    let mut led_val = false;
    let mut prev = false;

    loop {
        let cur = board.button_pressed(); // key_value(&board) との違いを比べてみよう
        // ボタンを押す瞬間に LED が反転する
        if !prev && cur {
            led_val = !led_val;
            board.led_write(led_val);
        }
        prev = cur;
    }
}
