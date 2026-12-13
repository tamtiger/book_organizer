//! Book Organizer core: SQLite store, read-only scanner and funnel hasher.
//! Scanner and hasher never write to the scanned folders; only the DB file is written.

pub mod bookmeta;
pub mod classify;
pub mod cluster;
pub mod control;
pub mod csv;
pub mod dedupe;
pub mod embed;
pub mod executor;
pub mod hasher;
pub mod keep;
pub mod metadata;
pub mod mover;
pub mod namehint;
pub mod normalize;
pub mod planner;
pub mod recycle;
pub mod rename;
pub mod scanner;
pub mod service;
pub mod service_classify;
pub mod service_export;
pub mod service_move;
pub mod service_new;
pub mod service_rename;
pub mod service_semantic;
pub mod settings;
pub mod similar;
pub mod store;
pub mod testing;
