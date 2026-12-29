use std::time::{Duration, Instant};

use esp_idf_svc::hal::gpio::{Output, PinDriver};
use esp_idf_svc::sys::EspError;

pub struct Light<'a> {
    pin: PinDriver<'a, Output>,
    blink_started: Option<Instant>,
    last_toggle: Instant,
    blink_duration: Duration,
    blink_interval: Duration,
    led_on: bool,
}

impl<'a> Light<'a> {
    pub fn new(
        mut pin: PinDriver<'a, Output>,
        blink_interval: Duration,
    ) -> Result<Self, EspError> {
        pin.set_low()?;

        Ok(Self {
            pin,
            blink_started: None,
            last_toggle: Instant::now(),
            blink_duration: Duration::ZERO,
            blink_interval,
            led_on: false,
        })
    }

    pub fn blink(
        &mut self,
        duration: Duration,
    ) -> Result<(), EspError> {
        let now = Instant::now();

        self.pin.set_high()?;

        self.blink_started = Some(now);
        self.last_toggle = now;
        self.blink_duration = duration;
        self.led_on = true;

        Ok(())
    }

    pub fn update(&mut self) -> Result<(), EspError> {
        if let Some(start) = self.blink_started {
            if start.elapsed() >= self.blink_duration {
                self.stop()?;
            } else if self.last_toggle.elapsed() >= self.blink_interval {
                self.toggle()?;
            }
        }

        Ok(())
    }

    fn toggle(&mut self) -> Result<(), EspError> {
        if self.led_on {
            self.pin.set_low()?;
        } else {
            self.pin.set_high()?;
        }

        self.led_on = !self.led_on;
        self.last_toggle = Instant::now();

        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), EspError> {
        self.pin.set_low()?;

        self.led_on = false;
        self.blink_started = None;

        Ok(())
    }
}