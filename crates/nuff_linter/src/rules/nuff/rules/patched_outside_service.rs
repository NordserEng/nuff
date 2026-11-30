use nuff_macros::{ViolationMetadata, derive_message_formats};
use nuff_python_ast::{self as ast, Expr, ExprCall};
use nuff_text_size::Ranged;

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;

/// ## What it does
/// Checks for a test that patches an outside service's client with `monkeypatch.setattr`: any
/// attribute of a module that holds a configured outside function, or one of those functions where
/// another module imported it.
///
/// ## Why is this bad?
/// A patched client never runs, so the test skips the code that builds the request and reads the
/// answer, and it accepts whatever the patch returns, even an answer the service would never give.
/// A fake of the service itself, answering over the same protocol, runs the real client and keeps
/// the test to what the service says.
///
/// ## Scope
/// The rule reads `monkeypatch.setattr(target, "name", value)` and
/// `monkeypatch.setattr("dotted.name", value)`. A function another module imported is matched by its
/// name, since the rule sees one file at a time.
///
/// ## Example
/// ```python
/// def test_a_company_is_found(monkeypatch):
///     monkeypatch.setattr(brreg, "fetch_company", lambda org_number: {"navn": "Nordser AS"})
/// ```
///
/// Use instead:
/// ```python
/// def test_a_company_is_found():
///     ENHETSREGISTERET.companies["933111989"] = company("933111989", "Nordser AS", "AS", "2024-02-15")
/// ```
///
/// ## Options
/// - `lint.nuff.external-functions`
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "0.5.0", category = Category::Restriction)]
pub(crate) struct PatchedOutsideService {
    name: String,
}

impl Violation for PatchedOutsideService {
    #[derive_message_formats]
    fn message(&self) -> String {
        let PatchedOutsideService { name } = self;
        format!(
            "`{name}` belongs to an outside service; replace the service with a fake instead of patching its client"
        )
    }
}

/// NUF010
pub(crate) fn patched_outside_service(checker: &Checker, call: &ExprCall) {
    let external = &checker.settings().nuff.external_functions;
    if external.is_empty() || !is_monkeypatch_setattr(&call.func) {
        return;
    }
    let Some((target, attribute)) = patched(checker, call) else {
        return;
    };
    let outside = external.iter().any(|function| {
        let (module, name) = function.rsplit_once('.').unwrap_or(("", function));
        target == module || target.starts_with(&format!("{module}.")) || attribute == name
    });
    if outside {
        checker.report_diagnostic(
            PatchedOutsideService {
                name: format!("{target}.{attribute}"),
            },
            call.range(),
        );
    }
}

fn is_monkeypatch_setattr(func: &Expr) -> bool {
    let Expr::Attribute(ast::ExprAttribute { value, attr, .. }) = func else {
        return false;
    };
    attr.as_str() == "setattr"
        && value
            .as_name_expr()
            .is_some_and(|name| name.id.as_str() == "monkeypatch")
}

/// The module a `setattr` patches and the attribute it replaces, when both can be read.
fn patched(checker: &Checker, call: &ExprCall) -> Option<(String, String)> {
    let first = call.arguments.args.first()?;
    if let Expr::StringLiteral(dotted) = first {
        let dotted = dotted.value.to_str();
        let (target, attribute) = dotted.rsplit_once('.')?;
        return Some((target.to_string(), attribute.to_string()));
    }
    let Expr::StringLiteral(attribute) = call.arguments.args.get(1)? else {
        return None;
    };
    let target = checker
        .semantic()
        .resolve_qualified_name(first)?
        .to_string();
    Some((target, attribute.value.to_str().to_string()))
}
