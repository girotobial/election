//! Contains the basic building blocks of counting votes using Single Transferable Vote
//!
mod ballot;
mod counting;
pub mod quota;

pub use ballot::{Ballot, Vote};
pub use counting::count;
