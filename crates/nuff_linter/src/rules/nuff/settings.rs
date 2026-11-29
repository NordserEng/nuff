//! Settings for the `nuff` house rules.

use rustc_hash::FxHashMap;

use nuff_macros::CacheKey;

#[derive(Debug, Clone, CacheKey)]
pub struct Settings {
    pub blocking_functions: Vec<String>,
    pub external_functions: Vec<String>,
    pub foreign_key_modules: FxHashMap<String, String>,
    pub boundary_modules: Vec<String>,
    pub ambient_functions: Vec<String>,
    pub max_decisions: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            blocking_functions: Vec::new(),
            external_functions: Vec::new(),
            foreign_key_modules: FxHashMap::default(),
            boundary_modules: Vec::new(),
            ambient_functions: Vec::new(),
            max_decisions: 3,
        }
    }
}

impl Settings {
    /// Whether a module is where the outside world enters: a pattern's `*` stands for one segment.
    pub(crate) fn is_boundary(&self, module: &[String]) -> bool {
        self.boundary_modules.iter().any(|pattern| {
            let segments: Vec<&str> = pattern.split('.').collect();
            segments.len() == module.len()
                && segments
                    .iter()
                    .zip(module)
                    .all(|(segment, name)| *segment == "*" || segment == name)
        })
    }
}
