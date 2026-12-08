use std::sync::Arc;

use cel::{Context, Env};
use serde::{Deserialize, Serialize};
use vetis::{VetisResult, matcher::Matcher};

/// Matcher config builder
pub struct MatcherConfigBuilder {
    matcher: Option<Box<dyn vetis::matcher::MatcherConfig>>,
}

impl MatcherConfigBuilder {
    /// Allow set a field
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn matcher<M>(mut self, matcher: M) -> Self
    where
        M: vetis::matcher::MatcherConfig + 'static,
    {
        self.matcher = Some(Box::new(matcher));
        self
    }

    /// Build the `MatcherConfig` with the configured settings.
    ///
    /// # Returns
    ///
    /// * `VetisResult<MatcherConfig>` - The `MatcherConfig` with the configured settings.
    pub fn build(self) -> VetisResult<MatcherConfig> {
        let Some(matcher) = self.matcher else {
            return Err(vetis::errors::VetisError::matcher("Undefined matcher"));
        };

        Ok(MatcherConfig { matcher })
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
/// A struct with header matcher configuration.
///
/// # Fields
///
/// * `pattern` - Target uri to regex to matchw with.
/// * `replacement` - The replacement uri.
/// ```
pub struct MatcherConfig {
    matcher: Box<dyn vetis::matcher::MatcherConfig>,
}

#[typetag::serde(name = "not")]
impl vetis::matcher::MatcherConfig for MatcherConfig {
    fn boxed_clone(&self) -> Box<dyn vetis::matcher::MatcherConfig> {
        Box::new(self.clone())
    }

    fn boxed_matcher(&self) -> Box<dyn Matcher> {
        Box::new(NotMatcher::new(self.clone()))
    }
}

impl MatcherConfig {
    /// Creates a new `MatcherConfigBuilder` with default settings.
    ///
    /// # Returns
    ///
    /// * `MatcherConfigBuilder` - The builder.
    pub fn builder() -> MatcherConfigBuilder {
        MatcherConfigBuilder { matcher: None }
    }

    /// Return matcher
    ///
    /// # Returns
    ///
    /// * `&dyn vetis::matcher::MatcherConfig` - Matcher config.
    pub fn matcher(&self) -> &dyn vetis::matcher::MatcherConfig {
        self.matcher
            .as_ref()
    }
}

/// Header matcher
pub struct NotMatcher {
    inner: Box<dyn Matcher>,
}

impl NotMatcher {
    /// Create a new header matcher
    pub fn new(config: MatcherConfig) -> Self {
        NotMatcher {
            inner: config
                .matcher
                .boxed_matcher(),
        }
    }

    /// Return reference to the inner matcher
    pub fn inner(&self) -> &dyn Matcher {
        self.inner.as_ref()
    }

    /// Return mutable reference to the inner matcher
    pub fn inner_mut(&mut self) -> &mut dyn Matcher {
        self.inner.as_mut()
    }
}

impl Matcher for NotMatcher {
    fn compile(&mut self, engine: Arc<Env>) -> VetisResult<()> {
        self.inner
            .compile(engine)
    }

    fn is_match(&self, context: &Context) -> bool {
        !self
            .inner
            .is_match(context)
    }
}
