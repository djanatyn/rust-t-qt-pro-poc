#include <TFT_eSPI.h>

TFT_eSPI tft;

extern "C" void rust_draw_hello();

extern "C" void draw_text(int32_t x, int32_t y, const char *text) {
    tft.drawString(text, x, y, 2);
}

void setup() {
    tft.init();
    tft.setRotation(0);
    tft.fillScreen(TFT_BLACK);
    tft.setTextColor(TFT_WHITE, TFT_BLACK);
    tft.setTextDatum(MC_DATUM);

    rust_draw_hello();
}

void loop() {
    delay(10);
}
