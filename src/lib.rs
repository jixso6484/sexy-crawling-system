pub mod core;
pub mod repository;

// Re-export main components
pub use core::memory::DatabaseManager;
pub use repository::{ProductRepository, PriceRepository, PatternRepository};