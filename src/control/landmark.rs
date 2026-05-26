pub const LANDMARK_SCALE: f32 = 0.05;

use std::{f32::consts::{FRAC_PI_2, PI}};

use glam::Vec2;

use crate::math::Pose;

#[derive(Debug, Clone, Copy)]
pub enum Landmark {
    Start,
    QrZone,
    SourceZone,
    CentralRightCrossing,
    TemporaryStorageZone,
    UpperLeftTurn,
    FinalProcessingZone,
    UpperRightTurn,
    MrGlungus,
    Custom(Pose)
}

impl Landmark {
    pub fn pose(&self) -> Pose {
        let normalized = match self {
            Landmark::Start => Pose {
                position: Vec2::new(0.0, 0.0),
                rotation: PI,
            },

            Landmark::QrZone => Pose {
                position: Vec2::new(0.10, 0.40),
                rotation: PI,
            },

            Landmark::SourceZone => Pose {
                position: Vec2::new(0.10, 0.70),
                rotation: PI,
            },

            Landmark::CentralRightCrossing => Pose {
                position: Vec2::new(0.1, 0.52),
                rotation: FRAC_PI_2,
            },

            Landmark::TemporaryStorageZone => Pose {
                position: Vec2::new(0.95, 0.52),
                rotation: 0.0,
            },

            Landmark::UpperLeftTurn => Pose {
                position: Vec2::new(0.95, 0.95),
                rotation: -FRAC_PI_2,
            },

            Landmark::FinalProcessingZone => Pose {
                position: Vec2::new(0.50, 0.90),
                rotation: -FRAC_PI_2,
            },

            Landmark::UpperRightTurn => Pose {
                position: Vec2::new(0.05, 0.90),
                rotation: PI,
            },

            Landmark::MrGlungus => Pose {
                position: Vec2::new(0.05, 0.05),
                rotation: PI,
            },

            Landmark::Custom(pose) => *pose
        };
        normalized.scale(LANDMARK_SCALE)
    }
}
