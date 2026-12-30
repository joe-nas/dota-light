use std::error::Error;

use embedded_graphics::{
    mono_font::{ascii::FONT_6X10, MonoTextStyle},
    pixelcolor::BinaryColor,
    prelude::*,
    text::{Alignment, Text},
};

use esp_idf_svc::hal::i2c::I2cDriver;

use ssd1306::{mode::BufferedGraphicsMode, prelude::*, I2CDisplayInterface, Ssd1306};

type OledDriver<'a> =
    Ssd1306<I2CInterface<I2cDriver<'a>>, DisplaySize72x40, BufferedGraphicsMode<DisplaySize72x40>>;

pub struct Display<'a> {
    driver: OledDriver<'a>,
}

impl<'a> Display<'a> {
    pub fn new(i2c: I2cDriver<'a>) -> Result<Self, Box<dyn Error>> {
        let interface = I2CDisplayInterface::new(i2c);

        let mut driver = Ssd1306::new(interface, DisplaySize72x40, DisplayRotation::Rotate0)
            .into_buffered_graphics_mode();

        driver
            .init()
            .map_err(|e| format!("OLED initialization failed: {e:?}"))?;

        Ok(Self { driver })
    }

    pub fn show(&mut self, title: &str, message: &str) -> Result<(), Box<dyn Error>> {
        self.driver.clear_buffer();

        let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);

        Text::with_alignment(title, Point::new(36, 13), style, Alignment::Center)
            .draw(&mut self.driver)
            .map_err(|e| format!("OLED drawing failed: {e:?}"))?;

        Text::with_alignment(message, Point::new(36, 29), style, Alignment::Center)
            .draw(&mut self.driver)
            .map_err(|e| format!("OLED drawing failed: {e:?}"))?;

        self.driver
            .flush()
            .map_err(|e| format!("OLED flush failed: {e:?}"))?;

        Ok(())
    }

    pub fn clear(&mut self) -> Result<(), Box<dyn Error>> {
        self.driver.clear_buffer();

        self.driver
            .flush()
            .map_err(|e| format!("OLED clear failed: {e:?}"))?;

        Ok(())
    }
}
