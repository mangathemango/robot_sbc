use std::{f32::consts::FRAC_PI_2, time::Duration};

use crate::{ROBOT, control::{
    actions::{
        calibrate_placement::CalibratePlacement, calibrate_source::CalibrateSource, general::{OneShot, Sequence, WaitFor}
    },
    landmark::Landmark,
    routines::navigation::set_current_landmark_position,
}, math::Twist};

pub fn calibrate_at_source_zone() -> Sequence {
    Sequence::new("Calibrating at source zone")
        .then(CalibrateSource::new())
        .then(set_current_landmark_position(Landmark::SourceZone))
        .then(WaitFor::new(Duration::from_millis(100)))
        .then(OneShot::new(|| ROBOT.stm32_controller().set_twist(Twist::ZERO)))
}

pub fn calibrate_at_temporary_storage_zone() -> Sequence {
    Sequence::new("Calibrating at temporary storage zone")
        .then(CalibratePlacement::ground().while_keeping_rotation(0.0))
        .then(set_current_landmark_position(Landmark::TemporaryStorageZone))
}

pub fn calibrate_at_final_processing_zone() -> Sequence {
    Sequence::new("Calibrating at final processing zone (first round)")
        .then(CalibratePlacement::ground().while_keeping_rotation(-FRAC_PI_2))
        .then(set_current_landmark_position(Landmark::FinalProcessingZone))
}

pub fn calibrate_at_final_processing_zone_stacked() -> Sequence {
    Sequence::new("Calibrating at final processing zone (second round)")
        .then(CalibratePlacement::stack().while_keeping_rotation(-FRAC_PI_2))
        .then(set_current_landmark_position(Landmark::FinalProcessingZone))
}
