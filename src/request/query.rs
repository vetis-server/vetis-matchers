use cel::{Context, Env, Program, Value::Bool};
use compact_str::ToCompactString;
use serde::{Deserialize, Serialize};
use std::{
    fmt::{Debug, Display},
    sync::Arc,
};
use vetis::{Str, VetisResult, errors::VetisError, matcher::Matcher};

/// Matcher config builder
pub struct MatcherConfigBuilder<'a> {
    param: &'a str,
    value: &'a str,
}

impl<'a> MatcherConfigBuilder<'a> {
    /// Allow set a param
    ///
    /// # Arguments
    ///
    /// * `param` - A query param to match
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn param(mut self, param: &'a str) -> Self {
        self.param = param;
        self
    }

    /// Allow set a value
    ///
    /// # Arguments
    ///
    /// * `value` - A value param to match
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn value(mut self, value: &'a str) -> Self {
        self.value = value;
        self
    }

    /// Build the `MatcherConfig` with the configured settings.
    ///
    /// # Returns
    ///
    /// * `VetisResult<MatcherConfig>` - The `MatcherConfig` with the configured settings.
    pub fn build(self) -> VetisResult<MatcherConfig> {
        Ok(MatcherConfig {
            param: self
                .param
                .to_compact_string(),
            value: self
                .value
                .to_compact_string(),
        })
    }
}

#[derive(Clone, Serialize, Deserialize)]
/// A struct with request query matcher configuration.
///
/// # Fields
///
/// * `param` - Target uri to regex to match with.
/// * `value` - The replacement uri.
/// ```
pub struct MatcherConfig {
    param: Str,
    value: Str,
}

impl Display for MatcherConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "query({}, {})", self.param, self.value)
    }
}

impl Debug for MatcherConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("query")
            .field(&self.param)
            .field(&self.value)
            .finish()
    }
}

#[typetag::serde(name = "query")]
impl vetis::matcher::MatcherConfig for MatcherConfig {
    fn boxed_clone(&self) -> Box<dyn vetis::matcher::MatcherConfig> {
        Box::new(self.clone())
    }

    fn boxed_matcher(&self) -> Box<dyn Matcher> {
        Box::new(QueryMatcher::new(self.clone()))
    }
}

impl MatcherConfig {
    /// Creates a new `MatcherConfigBuilder` with default settings.
    ///
    /// # Returns
    ///
    /// * `MatcherConfigBuilder` - The builder.
    pub fn builder<'a>() -> MatcherConfigBuilder<'a> {
        MatcherConfigBuilder { param: "HOST", value: "localhost" }
    }

    /// Return param
    ///
    /// # Returns
    ///
    /// * `&str` - Query param.
    pub fn param(&self) -> &str {
        &self.param
    }

    /// Return mutable reference to the param
    ///
    /// # Returns
    ///
    /// * `&mut str` - Query param.
    pub fn param_mut(&mut self) -> &mut str {
        &mut self.param
    }

    /// Return value
    ///
    /// # Returns
    ///
    /// * `&str` - Header value.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Return mutable reference to the value
    ///
    /// # Returns
    ///
    /// * `&mut str` - Header value.
    pub fn value_mut(&mut self) -> &mut str {
        &mut self.value
    }
}

/// Header matcher
pub struct QueryMatcher {
    config: MatcherConfig,
    program: Option<Program>,
}

impl QueryMatcher {
    /// Create a new header matcher
    pub fn new(config: MatcherConfig) -> Self {
        QueryMatcher { config, program: None }
    }

    /// Return reference to the hook configuration
    pub fn config(&self) -> &MatcherConfig {
        &self.config
    }

    /// Return mutable reference to the hook configuration
    pub fn config_mut(&mut self) -> &mut MatcherConfig {
        &mut self.config
    }
}

impl Matcher for QueryMatcher {
    fn compile(&mut self, engine: Arc<Env>) -> VetisResult<()> {
        self.program = Some(
            engine
                .compile(
                    &self
                        .config
                        .to_string(),
                )
                .map_err(|e| VetisError::matcher(e.to_compact_string()))?,
        );
        Ok(())
    }

    fn is_match(&self, context: &Context) -> bool {
        let Some(ref program) = self.program else {
            return false;
        };

        if let Ok(Bool(res)) = program.execute(context) { res } else { false }
    }
}
