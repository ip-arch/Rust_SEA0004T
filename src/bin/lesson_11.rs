// SPDX-License-Identifier: GPL-3.0-or-later
// lesson_11: 温度と湿度を測って表示する
//
// C 版は time_millis() で 1 秒ごとに測っているが、
// millis は後のレッスンで追加するので、ここでは delay_ms で 1 秒待つ。
#![no_std]
#![no_main]

use panic_halt as _;
use sea0004t::{Board, delay_ms, fixed, lcd_printf, println};

#[arduino_hal::entry]
fn main() -> ! {
    let mut board = Board::new();
    let mut count: u8 = 0;

    while !board.lcd_init() {
        println!(board, "Could not init backpack. Check wiring.");
        delay_ms(50);
    }
    println!(board, "Backpack init'd.");
    if !board.dht20_init() {
        println!(board, "DHT20 not found");
    }

    board.lcd_print_lines("Temp:", "Humi:");

    loop {
        let mut temp: i16 = 0;
        let mut humi: i16 = 0;

        if board.dht20_read(&mut temp, &mut humi) != 0 {
            println!(board, "DHT20 read error");
            delay_ms(1000);
            continue;
        }

        if count % 10 == 0 {
            // 10 回ごとに見出しを出す
            count = 0;
            println!(board, "");
            println!(board, "Type\tHumidity (%)\tTemp (C)");
        }
        count += 1;

        // temp と humi は 10 倍した整数 (243 なら 24.3)
        let t = fixed(temp as i32, 1);
        let h = fixed(humi as i32, 1);
        println!(board, "DHT20 \t{}\t{}", h, t);

        lcd_printf!(board, 5, 0, "{} C    ", t);
        lcd_printf!(board, 5, 1, "{} %    ", h);

        delay_ms(1000);
    }
}
