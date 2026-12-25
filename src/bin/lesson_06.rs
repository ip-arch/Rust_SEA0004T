// SPDX-License-Identifier: GPL-3.0-or-later
// lesson_06: 暗くなったら LED を点ける街灯
#![no_std]
#![no_main]

use panic_halt as _;
use sea0004t::{Board, delay_ms, println};

#[arduino_hal::entry]
fn main() -> ! {
    let mut board = Board::new();

    if board.bh1750_init() {
        println!(board, "BH1750 Advanced begin");
    } else {
        println!(board, "Error initialising BH1750");
    }

    loop {
        let lux = board.bh1750_read_lux();
        println!(board, "[-] Light: [{}] lx", lux);

        // 100 lx 以下なら暗いので点灯
        board.led_write(lux <= 100);

        delay_ms(120); // 照度センサの測定が更新される間隔
    }
}
