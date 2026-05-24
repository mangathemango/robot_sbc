use std::{
    f32::consts::{FRAC_PI_2, PI},
    time::{Duration, Instant},
};

use glam::Vec2;

use crate::{
    ROBOT,
    control::{
        actions::{
            extend_arm::ExtendArm,
            find_qr::FindQr,
            general::{OneShot, Sequence, WaitFor},
            r#move::{Move},
        },
        landmark::Landmark,
        routines::{
            navigation::
                set_current_landmark
            ,
            utils::{
                beep, set_oled_display_text_qr, set_oled_display_text_start,
                setup,
            },
        },
    },
};

pub fn test_sequence() -> Sequence {
    Sequence::new("Test Sequence")
        .then(beep())
        .then(set_oled_display_text_start())
        .then(full_movement_sequence())
}

pub fn test_horizontal_arm() -> Sequence {
    Sequence::new("Test").then(ExtendArm::to_position(10000))
}

pub fn full_movement_sequence() -> Sequence {
    Sequence::new("Full movement sequences")
        .then(setup())
        .then(Move::start_from(Landmark::Start).to(Landmark::QrZone))
        .then(FindQr::new())
        .then(set_oled_display_text_qr())
        .then(set_current_landmark(Landmark::QrZone))
        .then(Move::start_from(Landmark::QrZone).to(Landmark::SourceZone))
    // .then(Move::to(Landmark::CentralRightCrossing))
    // .then(Move::to(Landmark::TemporaryStorageZone).policy(MotionPolicyPreset::Custom(
    //     MotionPolicy {
    //         linear_pid: PidController::new(0.6, 0.0, 0.1, 0.002, 0.0),
    //         angular_pid: PidController::new(-0.002, -0.0005, -0.0005, 0.01, 1.0),
    //         settle_time: Duration::from_millis(500),
    //     }
    // )).mode(ControlMode::TranslateOnly))
    // .then(Move::to(Landmark::TemporaryStorageZone))
    // .then(Move::to(Landmark::UpperLeftTurn))
    // .then(Move::to(Landmark::FinalProcessingZone)   )
    // .then(Move::to(Landmark::UpperRightTurn)        )
    // .then(Move::to(Landmark::SourceZone)            )
    // .then(Move::to(Landmark::CentralRightCrossing)  )
    // .then(Move::to(Landmark::TemporaryStorageZone).policy(MotionPolicyPreset::Custom(
    //     MotionPolicy {
    //         linear_pid: PidController::new(0.6, 0.0, 0.1, 0.002, 0.0),
    //         angular_pid: PidController::new(-0.002, -0.0005, -0.0005, 0.01, 1.0),
    //         settle_time: Duration::from_millis(500),
    //     }
    // )).mode(ControlMode::TranslateOnly))
    // .then(Move::to(Landmark::TemporaryStorageZone))
    // .then(Move::to(Landmark::UpperLeftTurn)         )
    // .then(Move::to(Landmark::FinalProcessingZone)   )
    // .then(Move::to(Landmark::UpperRightTurn)        )
    // .then(Move::to(Landmark::Start)                 )
}

pub fn test_movement() -> Sequence {
    Sequence::new("Movement")
        .then(OneShot::new(|| {
            ROBOT
                .stm32_controller()
                .set_wheel_velocities([100, 100, 100, 100]);
        }))
        .then(WaitFor::new(Duration::from_millis(500)))
        .then(OneShot::new(|| {
            ROBOT.stm32_controller().set_wheel_velocities([0, 0, 0, 0]);
        }))
}
