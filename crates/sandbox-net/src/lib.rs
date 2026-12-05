//! Original 5065 compatibility transport, separate from game presentation.
pub mod actors;
pub mod battle_power;
pub mod combat;
pub mod creation;
pub mod crypto;
pub mod dialog;
pub mod entities;
pub mod ground;
pub mod guild;
pub mod items;
pub mod movement;
pub mod packet;
pub mod portals;
pub mod session;
pub mod social;
pub mod state;
pub mod telemetry;
pub mod warehouse;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
