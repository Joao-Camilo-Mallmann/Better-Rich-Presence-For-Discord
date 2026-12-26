//! Tests of the presence engine, one file per feature. `support.rs` runs the
//! engine with fakes and a paused clock. A new feature gets its own file,
//! registered below.

mod application_id;
mod claude;
mod games;
mod idle;
mod publishing;
mod support;
mod timers;
