use std::time::{Duration, Instant};

use crate::{
    ROBOT,
    control::{
        actions::general::{OneShot, Sequence, WaitUntil},
        landmark::Landmark,
        routines::navigation::set_current_landmark,
    },
};

pub fn setup() -> Sequence {
    Sequence::new("Setting up")
        .then(set_current_landmark(Landmark::Start))
        .then(OneShot::new(|| ROBOT.qr_state_mut().reset()))
}

pub fn wait_for_qr() -> WaitUntil {
    WaitUntil::new("Qr is scanned", Duration::from_millis(100), || {
        (ROBOT.qr_state().color_queue_1.is_some() && ROBOT.qr_state().color_queue_2.is_some())
            || !ROBOT.qr_state().driver_is_connected
    })
}

pub fn set_oled_display_text_start() -> OneShot {
    OneShot::new(|| ROBOT.stm32_controller().set_display_text("Started!".into()))
}

pub fn set_oled_display_text_stop() -> OneShot {
    OneShot::new(|| ROBOT.stm32_controller().set_display_text("Stopped".into()))
}

pub fn set_oled_display_text_qr() -> OneShot {
    OneShot::new(|| {
        let qr_text = ROBOT.qr_state().code.clone();
        if let Some(text) = qr_text {
            ROBOT.stm32_controller().set_display_text(text)
        } else {
            ROBOT.stm32_controller().set_display_text("NO QR:(".into())
        }
    })
}

pub fn beep() -> OneShot {
    OneShot::new(|| ROBOT.stm32_controller().beep())
}
