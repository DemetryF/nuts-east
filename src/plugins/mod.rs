pub mod camera_movement;
pub mod fighter;
pub mod tank;

pub use {
    camera_movement::{CameraMovementPlugin, LookTarget},
    fighter::{Fighter, FighterMissiles, FighterPlugin},
    tank::{Tank, TankPlugin, TurretAngle},
};
