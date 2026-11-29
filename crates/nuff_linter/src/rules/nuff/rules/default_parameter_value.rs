use nuff_macros::{ViolationMetadata, derive_message_formats};
use nuff_python_ast::StmtFunctionDef;
use nuff_text_size::Ranged;

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;

/// ## What it does
/// Checks for a parameter with a default value, outside the modules configured as the boundary.
///
/// ## Why is this bad?
/// A default is a decision made once for every caller, and the callers it was wrong for never find
/// out. Without one, each caller says what it means, and a test passes what it means too. The
/// boundary, such as a web framework's routes and dependencies, is where values are supplied for the
/// caller, so defaults stay legal there.
///
/// ## Example
/// ```python
/// def next_invoice_number(session, company_id, lock=True): ...
/// ```
///
/// Use instead:
/// ```python
/// def next_invoice_number(session, company_id, lock): ...
/// ```
///
/// ## Options
/// - `lint.nuff.boundary-modules`
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "0.4.0", category = Category::Restriction)]
pub(crate) struct DefaultParameterValue {
    name: String,
}

impl Violation for DefaultParameterValue {
    #[derive_message_formats]
    fn message(&self) -> String {
        let DefaultParameterValue { name } = self;
        format!("Parameter `{name}` has a default; have every caller pass it")
    }
}

/// NUF006
pub(crate) fn default_parameter_value(checker: &Checker, function_def: &StmtFunctionDef) {
    if checker
        .module
        .qualified_name()
        .is_some_and(|module| checker.settings().nuff.is_boundary(module))
    {
        return;
    }
    for parameter in function_def.parameters.iter_non_variadic_params() {
        if let Some(default) = parameter.default() {
            checker.report_diagnostic(
                DefaultParameterValue {
                    name: parameter.name().to_string(),
                },
                default.range(),
            );
        }
    }
}
