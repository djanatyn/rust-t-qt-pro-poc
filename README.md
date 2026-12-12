i got a couple [$12 Lilygo T-QT Pro ESP32](https://lilygo.cc/products/t-qt-pro?variant=42568397324469) devices recently, and i brought rust over!

<p align="center">
  <img src="./tqt_howdy.webp" alt="photo of 'howdy from rust!' text on a tiny 128x128 screen" />
</p>

---

```rust
#[unsafe(no_mangle)]
pub extern "C" fn rust_draw_hello() {
    // null-terminated static string
    static TEXT: &[u8] = b"howdy from rust!\0";

    // does this have to be unsafe? probably!
    unsafe {
        draw_text(64, 64, TEXT.as_ptr().cast());
    }
}
```

# setup

starting with `cargo` and `arduino-cli`, you'll need `espup` and the board definitions:
```bash
URL="https://raw.githubusercontent.com/espressif/arduino-esp32/gh-pages/package_esp32_index.json"

# add esp32 cores to index
arduino-cli core update-index \
  --additional-urls "${URL}"
# install core
arduino-cli core install \
  --additional-urls "${URL}" \
  esp32:esp32@4.0.0

# install espup and esp32s3 target
cargo install espup --locked && \
  espup install --targets esp32s3
```

# flashing firmware

requires:
- `$PORT`: your arduino port (usually in `/dev`)
- `$ARDUINO_LIBRARY`: path to `T-QT/lib`

```bash
FLASH="FlashSize=8M"
PARTITION="PartitionScheme=default"
PSRAM="PSRAM=disabled"
USBMODE="USBMode=hwcdc"
CDC="CDCOnBoot=cdc"
UPLOAD="UploadSpeed=921600"

ARDUINO_SETTINGS="${FLASH},${PARTITION},${PSRAM},${USBMODE},${CDC},${UPLOAD}"
ARDUINO_LIBRARY="${HOME}/code/T-QT/lib"

RUST_OBJ="target/xtensa-esp32s3-none-elf/release/librust_poc.a"
 
# building RUST_OBJfile for eps32s3
cargo +esp build --release --target xtensa-esp32s3-none-elf

# compile and upload sketch
arduino-cli compile --upload \
  --fqbn "esp32:esp32:esp32s3:${ARDUINO_SETTINGS}" \
  --build-property "build.extra_libs=${RUST_OBJ}" \
  --libraries "${ARDUINO_LIBRARY}" \
  --port "${PORT}" \
  arduino
```
