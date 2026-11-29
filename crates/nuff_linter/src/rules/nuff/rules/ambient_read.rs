use nuff_macros::{ViolationMetadata, derive_message_formats};
use nuff_python_ast::ExprCall;
use nuff_text_size::Ranged;

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;

/// ## What it does
/// Checks for a call to a configured function that reads the world, such as the clock or the
/// settings, outside the modules configured as the boundary.
///
/// ## Why is this bad?
/// A function that reads the clock or the settings itself hides an input: its answer changes with
/// the day and the environment, and a test can only change that by patching a module. Read once at
/// the boundary and passed down as a parameter, the same value reaches every function that needs it,
/// and a test sets it by calling.
///
/// ## Example
/// ```python
/// from datetime import date
///
///
/// def is_overdue(due: date) -> bool:
///     return due < date.today()
/// ```
///
/// Use instead:
/// ```python
/// from datetime import date
///
///
/// def is_overdue(due: date, today: date) -> bool:
///     return due < today
/// ```
///
/// ## Options
/// - `lint.nuff.ambient-functions`
/// - `lint.nuff.boundary-modules`
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "0.4.0", category = Category::Restriction)]
pub(crate) struct AmbientRead {
    name: String,
}

impl Violation for AmbientRead {
    #[derive_message_formats]
    fn message(&self) -> String {
        let AmbientRead { name } = self;
        format!("`{name}` reads the world below the boundary; take its value as a parameter")
    }
}

/// NUF007
pub(crate) fn ambient_read(checker: &Checker, call: &ExprCall) {
    let ambient = &checker.settings().nuff.ambient_functions;
    if ambient.is_empty() {
        return;
    }
    let Some(qualified_name) = checker.semantic().resolve_qualified_name(&call.func) else {
        return;
    };
    let name = qualified_name.to_string();
    if !ambient.contains(&name) {
        return;
    }
    if checker
        .module
        .qualified_name()
        .is_some_and(|module| checker.settings().nuff.is_boundary(module))
    {
        return;
    }
    checker.report_diagnostic(AmbientRead { name }, call.func.range());
}
