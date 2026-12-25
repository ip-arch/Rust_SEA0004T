# sea0004t (Rust 版)

SEA0004T ボード (ATmega328P) を Rust で動かす教材のひな型です。C 版 (`C-Seminar-for-SEA0004T`) の
`bsp/` に当たるライブラリ (`src/lib.rs`) と、レッスンのプログラム (`src/bin/`) が入っています。


## 構成

```text
sea0004t/
  Cargo.toml            パッケージ設定 (依存、ビルドの最適化)
  rust-toolchain.toml   nightly-2026-10-31 を自動で導入
  Ravedude.toml         書き込みの設定 (board = "uno")
  .cargo/config.toml    ターゲット avr-none、書き込みコマンド (ravedude)
  src/lib.rs            ボードのライブラリ (Board)
  src/bin/lesson_NN.rs  各レッスン
```

## 準備 (初回のみ)

1. `avr-gcc` (Microchip の AVR 8-bit GNU Toolchain) と `avrdude` を PATH に通す
2. `cargo +stable install ravedude`
3. `rustup toolchain install nightly-2026-10-31 --profile minimal --component rust-src` (約 100 MiB)

## 実行

```powershell
cargo run --bin lesson_01 -- -P COM5
```

- COM 番号は、デバイスマネージャーの「USB-SERIAL CH340 (COMx)」で確認します。
- `-P COM5` の代わりに、環境変数 `RAVEDUDE_PORT` でも指定できます (`setx` のあとは VS Code を再起動)。
- 書き込み後にシリアルコンソールが開きます。**Ctrl+C で閉じてから**、次の `cargo run` を実行します。
- 初回は、`avr-hal` の取得とコンパイルに数分かかります。

## 自分のプログラムを作る

`src/bin/` の `lesson_NN.rs` を、`work_名前.rs` (半角英数字と `_`) としてコピーして編集します。
`Cargo.toml` の変更は不要です。

```powershell
cargo run --bin work_mytest -- -P COM5
```

## Board の関数 (C 版との対応)

| C 版 | Rust 版 |
|---|---|
| `sea_led_on()` / `off` / `toggle` / `write` | `board.led_on()` / `led_off()` / `led_toggle()` / `led_write(bool)` |
| `sea_relay_write(on)` | `board.relay_write(bool)` |
| `sea_button_pressed()` | `board.button_pressed()` |
| `sea_pir_detected()` | `board.pir_detected()` |
| `adc_read(ADC_POT)` など | `board.adc_pot()` / `adc_sound()` / `adc_moisture()` |
| `pwm_init()` / `pwm_write(duty)` | `board.pwm_init()` / `pwm_write(u8)` |
| `i2c_write` / `i2c_read` / `i2c_write_read` | `board.i2c_write(addr, &[..])` など (成功なら true) |
| `lcd_init()` ほか `lcd_*` | `board.lcd_init()` ほか `board.lcd_*` |
| `printf` / `puts` | `println!(board, "...", 値)` |
| `snprintf` + `lcd_print_at` | `lcd_printf!(board, 列, 行, "...", 値)` |
| `sea_fixed_str(buf, n, 値, 桁)` | `fixed(値, 桁)` を `{}` で表示 (例: `fixed(243, 1)` → `24.3`) |
| `bh1750_init()` / `bh1750_read_lux()` | `board.bh1750_init()` / `bh1750_read_lux()` |
| `dht20_init()` / `dht20_read(&t, &h)` | `board.dht20_init()` / `dht20_read(&mut t, &mut h)` (成功なら 0) |
| `delay_ms(ms)` / `sea_map(...)` | `delay_ms(ms)` / `map(...)` |

`printf` と違い、`println!` では小数 (`f32`、`f64`) を表示できません。C 版と同じ固定小数点 (温度×10 など) で扱います。

## まだ入っていないもの

`millis`/`micros`、サーボ、ブザー、超音波、赤外線リモコン、加速度 (LSM6DS3)、音センサのデジタル入力。
レッスンを移植するときに `lib.rs` へ追加します。

## 注意

- Timer1 を使う機能 (PWM とサーボ) は、同時には使えません。C 版と同じです。



## レッスン一覧

「授業ノート」は [`lectures/`](lectures/) に格納されているPDF、「サンプル」は各レッスンのサンプルコードのフォルダーです。

### 第1部：概要と開発環境導入

| 章 | 内容 | 授業ノート | サンプル |
|---:|---|---|---|
| 1 | SEA0004Tキットの説明| [PDF](<lectures/setup/１．SEA0004Tキットの説明.pdf>) |  |
| 2 | キットのマイコンATmega328Pの操作| [PDF](<lectures/setup/２．キットのマイコンATmega328Pの操作.pdf>) | - |
| 3 | AVRコンパイラやダウンロードツール類のインストール | [PDF](<lectures/setup/３．AVRコンパイラやダウンロードツール類のインストール.pdf>) | - |
| 4 | AVR-HALを用いたプロジェクト作成| [PDF](<lectures/setup/４．AVR-HALを用いたプロジェクト作成.pdf>) | - |

