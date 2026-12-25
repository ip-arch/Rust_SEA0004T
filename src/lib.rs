// SPDX-License-Identifier: GPL-3.0-or-later
//! SEA0004T ボード用ライブラリ (BSP)。C 版の `bsp/` に相当する。
//!
//! C 版と同じように、`Board` の関数を呼ぶだけでボードの部品を使える。
//!
//! ```ignore
//! let mut board = Board::new();       // 最初に 1 回だけ呼ぶ
//! board.led_on();
//! ```
//!
//! ピン割り当て (SEA0004T)
//!   D10 LED (PWM 可)   D7 ボタン (押すと LOW)   D4 リレー
//!   A0 可変抵抗   A1 音センサ   A2 人感センサ   A3 土壌水分
//!   A4/A5 I2C (LCD, 温湿度 DHT20, 照度 BH1750, 加速度)
#![no_std]

pub use arduino_hal::{delay_ms, delay_us};
pub use ufmt;

use arduino_hal::adc::Channel;
use arduino_hal::hal::port::{PD0, PD1};
use arduino_hal::pac::{TC1, USART0};
use arduino_hal::port::{Pin, mode};
use arduino_hal::{Adc, I2c, Peripherals};
use embedded_hal::i2c::I2c as _;

/// シリアル通信 (USB 経由で PC のモニタに出力する)
pub type Serial = arduino_hal::Usart<USART0, Pin<mode::Input, PD0>, Pin<mode::Output, PD1>>;

/// シリアルに文字を出力する。`println!` とほぼ同じ書き方で、最初に `board` を渡す。
///
/// ```ignore
/// println!(board, "adc={} duty={}", adc, duty);
/// ```
///
/// 使える書式は `{}` (整数・文字列) など。小数 (f32/f64) は表示できない。
#[macro_export]
macro_rules! println {
    ($board:expr, $($arg:tt)*) => {{
        let _ = $crate::ufmt::uwriteln!(&mut $board.serial, $($arg)*);
    }};
}

/// LCD の指定位置に、書式付きで表示する (C 版の `snprintf` + `lcd_print_at` に相当)。
///
/// ```ignore
/// lcd_printf!(board, 0, 0, "A3:{}", value);   // 1 行目の左端から表示
/// ```
#[macro_export]
macro_rules! lcd_printf {
    ($board:expr, $col:expr, $row:expr, $($arg:tt)*) => {{
        $board.lcd_set_cursor($col, $row);
        let _ = $crate::ufmt::uwrite!(&mut $board.lcd(), $($arg)*);
    }};
}

/// 固定小数点の数値。`{}` で小数点つきに表示できる (C 版の `sea_fixed_str` に相当)。
/// `value` は 10 の `decimals` 乗倍した整数。例: `fixed(243, 1)` → `24.3`
pub struct Fixed {
    value: i32,
    decimals: u8,
}

/// 固定小数点の数値を作る。`println!(board, "{}", fixed(243, 1))` → `24.3`
pub fn fixed(value: i32, decimals: u8) -> Fixed {
    Fixed { value, decimals }
}

impl ufmt::uDisplay for Fixed {
    fn fmt<W>(&self, f: &mut ufmt::Formatter<'_, W>) -> Result<(), W::Error>
    where
        W: ufmt::uWrite + ?Sized,
    {
        let mut scale: u32 = 1;
        for _ in 0..self.decimals {
            scale *= 10;
        }
        let a: u32 = self.value.unsigned_abs();
        let int_part = a / scale;
        let frac_part = a % scale;

        if self.value < 0 {
            f.write_str("-")?;
        }
        ufmt::uDisplay::fmt(&int_part, f)?;
        if self.decimals > 0 {
            f.write_str(".")?;
            // 小数部を 0 埋めで 1 桁ずつ表示する
            let mut div = scale / 10;
            while div > 0 {
                let digit = ((frac_part / div) % 10) as u8;
                ufmt::uDisplay::fmt(&digit, f)?;
                div /= 10;
            }
        }
        Ok(())
    }
}

// ---- LCD (I2C バックパック: MCP23008 -> HD44780 の 4bit 接続) ----
const LCD_I2C_ADDR: u8 = 0x21;
const MCP_IODIR: u8 = 0x00;
const MCP_GPIO: u8 = 0x09;
const BIT_RS: u8 = 1 << 1;
const BIT_E: u8 = 1 << 2;
const MASK_DATA: u8 = 0x78; // GP3〜GP6 = LCD の D4〜D7
const BIT_BACKLIGHT: u8 = 1 << 7;

const CMD_CLEAR: u8 = 0x01;
const CMD_ENTRYMODE: u8 = 0x06; // 左から右へ書く
const CMD_DISPLAYON: u8 = 0x0C; // 表示 ON、カーソル OFF
const CMD_FUNCSET: u8 = 0x28; // 4bit、2 行、5x8 ドット
const CMD_SETDDRAM: u8 = 0x80;

// ---- 照度センサ BH1750 ----
const BH1750_ADDR: u8 = 0x5C;
const BH1750_CONT_HRES: u8 = 0x10; // 連続・高分解能モード (1 lx)
const BH1750_MTREG_DEFAULT: u8 = 69;

// ---- 温湿度センサ DHT20 ----
const DHT20_ADDR: u8 = 0x38;

fn crc8(data: &[u8]) -> u8 {
    let mut crc: u8 = 0xFF;
    for &byte in data {
        crc ^= byte;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 { (crc << 1) ^ 0x31 } else { crc << 1 };
        }
    }
    crc
}

/// 数値の範囲変換 (Arduino の map と同じ)
pub fn map(x: i32, in_min: i32, in_max: i32, out_min: i32, out_max: i32) -> i32 {
    (x - in_min) * (out_max - out_min) / (in_max - in_min) + out_min
}

/// SEA0004T ボード全体。マイコンの周辺機能とピンをまとめて持つ。
pub struct Board {
    /// シリアル通信 (`println!` マクロが使う)
    pub serial: Serial,
    led: Pin<mode::Output>,
    relay: Pin<mode::Output>,
    button: Pin<mode::Input<mode::Floating>>,
    pir: Pin<mode::Input<mode::Floating>>,
    adc: Adc,
    ch_pot: Channel,
    ch_sound: Channel,
    ch_moisture: Channel,
    i2c: I2c,
    tc1: TC1,
    lcd_bits: u8, // LCD 拡張チップに出している値
}

impl Board {
    /// ボードを初期化する。プログラムの最初に 1 回だけ呼ぶ。
    pub fn new() -> Board {
        let dp = Peripherals::take().unwrap();
        let pins = arduino_hal::pins!(dp);

        let serial = arduino_hal::default_serial!(dp, pins, 115200);

        let mut adc = Adc::new(dp.ADC, Default::default());
        let ch_pot = pins.a0.into_analog_input(&mut adc).into_channel();
        let ch_sound = pins.a1.into_analog_input(&mut adc).into_channel();
        let ch_moisture = pins.a3.into_analog_input(&mut adc).into_channel();

        let i2c = I2c::new(
            dp.TWI,
            pins.a4.into_pull_up_input(),
            pins.a5.into_pull_up_input(),
            100_000,
        );

        Board {
            serial,
            led: pins.d10.into_output().downgrade(),
            relay: pins.d4.into_output().downgrade(),
            button: pins.d7.into_floating_input().downgrade(),
            pir: pins.a2.into_floating_input().downgrade(),
            adc,
            ch_pot,
            ch_sound,
            ch_moisture,
            i2c,
            tc1: dp.TC1,
            lcd_bits: BIT_BACKLIGHT,
        }
    }

    // ---------------- LED / リレー / ボタン / 人感センサ ----------------

    pub fn led_on(&mut self) {
        self.led.set_high();
    }

    pub fn led_off(&mut self) {
        self.led.set_low();
    }

    pub fn led_toggle(&mut self) {
        self.led.toggle();
    }

    pub fn led_write(&mut self, on: bool) {
        if on {
            self.led.set_high();
        } else {
            self.led.set_low();
        }
    }

    pub fn relay_write(&mut self, on: bool) {
        if on {
            self.relay.set_high();
        } else {
            self.relay.set_low();
        }
    }

    /// ボタンを押している間 true
    pub fn button_pressed(&self) -> bool {
        self.button.is_low()
    }

    /// 人を検知している間 true
    pub fn pir_detected(&self) -> bool {
        self.pir.is_high()
    }

    // ---------------- ADC ----------------
    // (音センサをデジタル入力として読む sound_digital は、lesson_18 で追加する)

    /// 可変抵抗 (A0)。0〜1023
    pub fn adc_pot(&mut self) -> u16 {
        self.adc.read_blocking(&self.ch_pot)
    }

    /// 音センサ (A1) のアナログ値。0〜1023
    pub fn adc_sound(&mut self) -> u16 {
        self.adc.read_blocking(&self.ch_sound)
    }

    /// 土壌水分センサ (A3)。0〜1023
    pub fn adc_moisture(&mut self) -> u16 {
        self.adc.read_blocking(&self.ch_moisture)
    }

    // ---------------- PWM (LED の明るさ。D10 = OC1B、Timer1) ----------------
    // Timer1 は、サーボ (lesson_12 など) と同時には使えない。

    /// 高速 PWM 8bit、1/64 分周 (約 976Hz)
    pub fn pwm_init(&mut self) {
        self.tc1.tccr1a().modify(|_, w| w.wgm1().set(0b01));
        self.tc1.tccr1b().modify(|_, w| {
            w.wgm1().set(0b01);
            w.cs1().prescale_64()
        });
        self.tc1.ocr1b().write(|w| w.set(0));
    }

    /// LED の明るさ。0 (消灯) 〜 255 (最大の明るさ)
    pub fn pwm_write(&mut self, duty: u8) {
        if duty == 0 {
            // 完全に消灯
            self.tc1.tccr1a().modify(|_, w| w.com1b().disconnected());
            self.led.set_low();
        } else if duty == 255 {
            // 完全に点灯
            self.tc1.tccr1a().modify(|_, w| w.com1b().disconnected());
            self.led.set_high();
        } else {
            self.tc1.ocr1b().write(|w| w.set(duty as u16));
            self.tc1.tccr1a().modify(|_, w| w.com1b().match_clear());
        }
    }

    // ---------------- I2C ----------------

    /// addr のデバイスへデータを書く。成功なら true
    pub fn i2c_write(&mut self, addr: u8, data: &[u8]) -> bool {
        self.i2c.write(addr, data).is_ok()
    }

    /// addr のデバイスからデータを読む。成功なら true
    pub fn i2c_read(&mut self, addr: u8, buf: &mut [u8]) -> bool {
        self.i2c.read(addr, buf).is_ok()
    }

    /// 書いてから (リスタートで) 読む。レジスタ読み出し用。成功なら true
    pub fn i2c_write_read(&mut self, addr: u8, wdata: &[u8], rbuf: &mut [u8]) -> bool {
        self.i2c.write_read(addr, wdata, rbuf).is_ok()
    }

    // ---------------- LCD (16 文字 x 2 行) ----------------

    fn expander_write(&mut self, value: u8) -> bool {
        self.i2c_write(LCD_I2C_ADDR, &[MCP_GPIO, value])
    }

    /// 上位 4bit だけを LCD へ送って E を 1 回パルスさせる
    fn lcd_write4(&mut self, nibble: u8) {
        let mut v = self.lcd_bits & !(MASK_DATA | BIT_E);
        v |= (nibble & 0x0F) << 3;
        self.expander_write(v);
        delay_us(1);
        self.expander_write(v | BIT_E);
        delay_us(1);
        self.expander_write(v);
        delay_us(100);
        self.lcd_bits = v;
    }

    fn lcd_send(&mut self, value: u8, rs: bool) {
        if rs {
            self.lcd_bits |= BIT_RS;
        } else {
            self.lcd_bits &= !BIT_RS;
        }
        self.lcd_write4(value >> 4);
        self.lcd_write4(value);
    }

    fn lcd_command(&mut self, value: u8) {
        self.lcd_send(value, false);
    }

    /// LCD を初期化する。成功なら true、LCD が応答しなければ false
    pub fn lcd_init(&mut self) -> bool {
        // GP0 だけ入力、あとは出力
        if !self.i2c_write(LCD_I2C_ADDR, &[MCP_IODIR, 0x01]) {
            return false;
        }
        self.lcd_bits = BIT_BACKLIGHT;
        let bits = self.lcd_bits;
        self.expander_write(bits);

        delay_ms(50); // 電源投入後の待ち
        self.lcd_bits &= !(BIT_RS | BIT_E);

        // データシートの 4bit 初期化手順
        self.lcd_write4(0x03);
        delay_us(4500);
        self.lcd_write4(0x03);
        delay_us(4500);
        self.lcd_write4(0x03);
        delay_us(150);
        self.lcd_write4(0x02);

        self.lcd_command(CMD_FUNCSET);
        self.lcd_command(CMD_DISPLAYON);
        self.lcd_clear();
        self.lcd_command(CMD_ENTRYMODE);
        true
    }

    pub fn lcd_clear(&mut self) {
        self.lcd_command(CMD_CLEAR);
        delay_us(2000);
    }

    /// カーソルを動かす。col は 0〜15、row は 0 か 1
    pub fn lcd_set_cursor(&mut self, col: u8, row: u8) {
        let offset: u8 = if row == 0 { 0x00 } else { 0x40 };
        self.lcd_command(CMD_SETDDRAM | ((col & 0x3F) + offset));
    }

    /// 現在のカーソル位置から文字列を表示する (ASCII のみ)
    pub fn lcd_puts(&mut self, s: &str) {
        for b in s.bytes() {
            self.lcd_send(b, true);
        }
    }

    pub fn lcd_set_backlight(&mut self, on: bool) {
        if on {
            self.lcd_bits |= BIT_BACKLIGHT;
        } else {
            self.lcd_bits &= !BIT_BACKLIGHT;
        }
        let bits = self.lcd_bits;
        self.expander_write(bits);
    }

    /// 指定位置に文字列を書く
    pub fn lcd_print_at(&mut self, col: u8, row: u8, s: &str) {
        self.lcd_set_cursor(col, row);
        self.lcd_puts(s);
    }

    /// 1 行を空白で消す
    pub fn lcd_clear_row(&mut self, row: u8) {
        self.lcd_print_at(0, row, "                ");
    }

    /// 2 行まとめて書き換える (どちらも先に消す)
    pub fn lcd_print_lines(&mut self, line1: &str, line2: &str) {
        self.lcd_clear_row(0);
        self.lcd_clear_row(1);
        self.lcd_print_at(0, 0, line1);
        self.lcd_print_at(0, 1, line2);
    }

    // ---------------- 照度センサ (BH1750) ----------------

    /// BH1750 を初期化する。成功なら true
    pub fn bh1750_init(&mut self) -> bool {
        let mut ok = self.i2c_write(BH1750_ADDR, &[BH1750_CONT_HRES]);
        delay_ms(10);
        // 測定時間レジスタを標準値 (69) に設定
        ok &= self.i2c_write(BH1750_ADDR, &[0x40 | (BH1750_MTREG_DEFAULT >> 5)]);
        ok &= self.i2c_write(BH1750_ADDR, &[0x60 | (BH1750_MTREG_DEFAULT & 0x1F)]);
        ok &= self.i2c_write(BH1750_ADDR, &[BH1750_CONT_HRES]);
        delay_ms(180); // 最初の測定が終わるまで待つ
        ok
    }

    /// 明るさ (lx)。読めなかったときは 0。測定値は約 120ms ごとに更新される
    pub fn bh1750_read_lux(&mut self) -> u16 {
        let mut d = [0u8; 2];
        if !self.i2c_read(BH1750_ADDR, &mut d) {
            return 0;
        }
        let raw = ((d[0] as u32) << 8) | (d[1] as u32);
        (raw * 10 / 12) as u16 // raw / 1.2
    }

    // ---------------- 温湿度センサ (DHT20) ----------------

    fn dht20_status(&mut self) -> Option<u8> {
        let mut st = [0u8; 1];
        if self.i2c_read(DHT20_ADDR, &mut st) {
            Some(st[0])
        } else {
            None
        }
    }

    /// Aosong 社のデモコードに基づくレジスタ初期化
    fn dht20_reset_register(&mut self, reg: u8) -> bool {
        let mut v = [0u8; 3];
        if !self.i2c_write(DHT20_ADDR, &[reg, 0x00, 0x00]) {
            return false;
        }
        delay_ms(5);
        self.i2c_read(DHT20_ADDR, &mut v);
        delay_ms(10);
        if !self.i2c_write(DHT20_ADDR, &[0xB0 | reg, v[1], v[2]]) {
            return false;
        }
        delay_ms(5);
        true
    }

    fn dht20_reset_if_needed(&mut self) {
        let st = self.dht20_status().unwrap_or(0);
        if (st & 0x18) != 0x18 {
            self.dht20_reset_register(0x1B);
            self.dht20_reset_register(0x1C);
            self.dht20_reset_register(0x1E);
            delay_ms(10);
        }
    }

    /// DHT20 を初期化する。成功なら true
    pub fn dht20_init(&mut self) -> bool {
        delay_ms(100); // 電源投入後の待ち
        if self.dht20_status().is_none() {
            return false;
        }
        self.dht20_reset_if_needed();
        true
    }

    /// 温度と湿度を測る。どちらも 10 倍した整数 (例: 243 は 24.3)。
    /// 成功なら 0、失敗なら 0 以外を返す。
    pub fn dht20_read(&mut self, temp_x10: &mut i16, humi_x10: &mut i16) -> u8 {
        let mut b = [0u8; 7];

        self.dht20_reset_if_needed();
        if !self.i2c_write(DHT20_ADDR, &[0xAC, 0x33, 0x00]) {
            return 1;
        }

        delay_ms(80); // 測定時間
        for _ in 0..100 {
            // 測定中ビットが下りるまで待つ
            let busy = match self.dht20_status() {
                Some(st) => (st & 0x80) != 0,
                None => true,
            };
            if !busy {
                break;
            }
            delay_ms(1);
        }

        if !self.i2c_read(DHT20_ADDR, &mut b) {
            return 2;
        }
        if b == [0u8; 7] {
            return 3;
        }
        if crc8(&b[0..6]) != b[6] {
            return 4;
        }

        let raw_h = ((b[1] as u32) << 12) | ((b[2] as u32) << 4) | ((b[3] >> 4) as u32);
        let raw_t = (((b[3] & 0x0F) as u32) << 16) | ((b[4] as u32) << 8) | (b[5] as u32);

        *humi_x10 = ((raw_h * 1000) >> 20) as i16; // raw / 2^20 * 100 %
        *temp_x10 = (((raw_t * 2000) >> 20) as i32 - 500) as i16; // raw / 2^20 * 200 - 50 ℃
        0
    }

    /// LCD に数値などを書式付きで表示するための出力先。
    /// `ufmt::uwrite!(&mut board.lcd(), "T={}", t)` のように使う (lesson_05 以降で使用)。
    pub fn lcd(&mut self) -> LcdWriter<'_> {
        LcdWriter { board: self }
    }
}

/// LCD への出力先 (`ufmt::uwrite!` で使える)
pub struct LcdWriter<'a> {
    board: &'a mut Board,
}

impl ufmt::uWrite for LcdWriter<'_> {
    type Error = core::convert::Infallible;

    fn write_str(&mut self, s: &str) -> Result<(), Self::Error> {
        self.board.lcd_puts(s);
        Ok(())
    }
}
