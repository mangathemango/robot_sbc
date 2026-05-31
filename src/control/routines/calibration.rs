use std::f32::consts::FRAC_PI_2;

use crate::{control::{
    actions::{
        calibrate_placement::CalibratePlacement, calibrate_source::CalibrateSource, calibrate_temporary::CalibrateTemporary, general::Sequence, rotate_arm::RotateArm, stop::StopMovement
    },
    landmark::Landmark,
    routines::navigation::set_current_landmark_position,
}, devices::maixcam::circle::MaixcamCircleColor};

pub fn calibrate_at_finished_product_zone() -> Sequence {
    Sequence::new("Calibrating at source zone")
        .then(RotateArm::to_calibration())
        .then(CalibrateSource::new())
        .then(set_current_landmark_position(Landmark::FinishedProductZone))
        .then(StopMovement::new())
}

pub fn calibrate_at_temporary_storage_zone(color_queue: [MaixcamCircleColor; 3]) -> Sequence {
    Sequence::new("Calibrating at temporary storage zone")
        .then(RotateArm::to_calibration())
        .then(
            CalibrateTemporary::new(color_queue),
        )
        .then(set_current_landmark_position(
            Landmark::TemporaryStorageZone,
        ))
}

pub fn calibrate_at_final_processing_zone() -> Sequence {
    Sequence::new("Calibrating at final processing zone (first round)")
        .then(RotateArm::to_calibration())
        .then(
            CalibratePlacement::new()
                .while_keeping_rotation(-FRAC_PI_2)
                .with_angular_offset(1.0_f32.to_radians()),
        )
        .then(set_current_landmark_position(Landmark::FinalProcessingZone))
}

