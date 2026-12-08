#![doc = include_str!("../README.md")]
#![deny(missing_docs)]
/// Expression support
pub mod expr;
/// Grouped matcher
pub(crate) mod grouped;
/// Not matcher
pub(crate) mod not;
/// Request matchers
pub mod request;
/// Response matchers
pub mod response;

#[cfg(test)]
mod tests;

pub use grouped::{
    GroupedMatcher, MatcherConfig as GroupedMatcherConfig,
    MatcherConfigBuilder as GroupedMatcherConfigBuilder,
};

pub use not::{
    MatcherConfig as NotMatcherConfig, MatcherConfigBuilder as NotMatcherConfigBuilder, NotMatcher,
};
