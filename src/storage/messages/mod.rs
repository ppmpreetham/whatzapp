mod hits;
mod read;
mod write;

#[cfg(test)]
mod tests;

pub use hits::hits;
pub use read::{before, desc, oldest, replay, PAGE};
pub use write::save;
