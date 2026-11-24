//! Contains the basic building blocks of counting votes using Single Transferable Vote
//!
mod ballot;
pub mod counting;
pub mod quota;

pub use ballot::{Ballot, DisplayBallots, Vote};
