//! # Robot State
//!
//! Defines the central Robot structure used to share state
//! between all robot subsystems.
//!
//! The Robot acts as the primary synchronization point
//! for device communication, control systems, and debugging tools.


use crate::control::actions::general::Sequence;
use crate::control::states::odometry::OdometryState;
use crate::devices::gyro::state::GyroState;
use crate::devices::maixcam::state::MaixcamState;
use crate::devices::qr::state::QrState;
use crate::devices::stm32::controller::Stm32Controller;
use crate::devices::stm32::state::Stm32State;
use arc_swap::{ArcSwap, Guard};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};



/// Global shared robot state.
///
/// This structure contains the latest state produced by all
/// hardware interfaces and control systems.
///
/// All long-running threads access robot data through this type.
#[derive(Default)]
pub struct Robot {
    // Device states
    gyro_state: ArcSwap<GyroState>,
    stm32_state: ArcSwap<Stm32State>,
    maixcam_state: ArcSwap<MaixcamState>,
    qr_state: Arc<Mutex<QrState>>,

    // Control states
    odometry_state: Arc<Mutex<OdometryState>>,
    action_queue: Arc<Mutex<Sequence>>,

    stm32_controller: OnceLock<Stm32Controller>,
}

impl Robot {
    pub fn new() -> Self {
        Robot {
            gyro_state: ArcSwap::from_pointee(GyroState::new()),
            stm32_state: ArcSwap::from_pointee(Stm32State::new()),
            maixcam_state: ArcSwap::from_pointee(MaixcamState::new()),
            qr_state: Arc::new(Mutex::new(QrState::new())),
            odometry_state: Arc::new(Mutex::new(OdometryState::new())),
            action_queue: Arc::new(Mutex::new(Sequence::new("Action Queue"))),

            stm32_controller: OnceLock::new(),
        }
    }

    // READ METHODS
    /// Returns an atomically-loaded snapshot of the current gyroscope state.
    ///
    /// The returned snapshot remains valid even if the gyro task updates
    /// the shared state immediately afterward.
    pub fn gyro_state(&self) -> Guard<Arc<GyroState>> {
        self.gyro_state.load()
    }

    /// Returns an atomically-loaded snapshot of the current stm32 state.
    ///
    /// The returned value remains valid even if another thread updates
    /// the stm32 state immediately afterward.
    pub fn stm32_state(&self) -> Guard<Arc<Stm32State>> {
        self.stm32_state.load()
    }

    /// Returns an atomically-loaded snapshot of the current maixcam state.
    ///
    /// The returned value remains valid even if another thread updates
    /// the maixcam state immediately afterward.
    pub fn maixcam_state(&self) -> Guard<Arc<MaixcamState>> {
        self.maixcam_state.load()
    }

    /// Returns a snapshot of the current QR state.
    ///
    /// The internal mutex is released before this method returns.
    pub fn qr_state(&self) -> QrState {
        self.qr_state.lock().unwrap().clone()
    }

    /// Returns a snapshot of the current QR state.
    ///
    /// The internal mutex is released before this method returns.
    pub fn odometry_state(&self) -> OdometryState {
        self.odometry_state.lock().unwrap().clone()
    }


    /// Returns the STM32 controller.
    ///
    /// # Panics
    ///
    /// Panics if the STM32 controller has not yet been initialized.
    pub fn stm32_controller(&self) -> Stm32Controller {
        self.stm32_controller
            .get()
            .expect("STM32 controller not initialized")
            .clone()
    }


    // WRITE METHODS

    pub fn set_gyro_state(&self, state: GyroState) {
        self.gyro_state.store(Arc::new(state));
    }


    pub fn set_stm32_state(&self, state: Stm32State) {
        self.stm32_state.store(Arc::new(state));
    }


    pub fn set_maixcam_state(&self, state: MaixcamState) {
        self.maixcam_state.store(Arc::new(state));
    }

    pub fn set_stm32_controller(&self, controller: Stm32Controller) {
        self.stm32_controller.set(controller).unwrap()
    }

    /// Acquires a mutable reference to the QR state.
    ///
    /// Holding the returned guard prevents other threads from
    /// accessing the QR state until the guard is dropped.
    pub fn qr_state_mut(&self) -> MutexGuard<'_, QrState> {
        self.qr_state.lock().unwrap()
    }

    /// Acquires a mutable reference to the odometry state.
    ///
    /// Holding the returned guard prevents other threads from
    /// accessing the odometry state until the guard is dropped.
    pub fn odometry_state_mut(&self) -> MutexGuard<'_, OdometryState> {
        self.odometry_state.lock().unwrap()
    }

    /// Acquires a mutable reference to the global action queue.
    ///
    /// Holding the returned guard prevents other threads from
    /// accessing the action queue until the guard is dropped.
    pub fn action_queue_mut(&self) -> MutexGuard<'_, Sequence> {
        self.action_queue.lock().unwrap()
    }

}
