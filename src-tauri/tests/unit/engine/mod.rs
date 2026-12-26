//! Tests of the presence engine, one file per feature. `support.rs` runs the
//! engine with fakes and a paused clock. A new feature gets its own file,
//! registered below.

mod application_id;
mod claude;
mod idle;
mod publishing;
mod reconnect;
mod settle;
mod support;
mod timers;
