use nuff_macros::{ViolationMetadata, derive_message_formats};
use nuff_python_ast::{Expr, ExprAttribute, ExprCall};
use nuff_text_size::Ranged;

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;

const SESSION_METHODS: &[&str] = &[
    "execute",
    "scalar",
    "scalars",
    "get",
    "get_one",
    "add",
    "add_all",
    "delete",
    "flush",
    "commit",
    "refresh",
    "begin_nested",
];

const STATEMENTS: &[&str] = &[
    "sqlalchemy.select",
    "sqlalchemy.update",
    "sqlalchemy.insert",
    "sqlalchemy.delete",
    "sqlalchemy.text",
];

/// ## What it does
/// Checks for a database call in a module configured as the boundary: a method called on a name
/// `session`, or a SQLAlchemy statement built there.
///
/// ## Why is this bad?
/// A route that queries or writes the database holds a use case that only HTTP can reach. A test has
/// to go through a request to prove it, a job or another route cannot call it, and the transaction
/// ends wherever the route happens to commit. In a service, the use case is a plain function.
///
/// ## Example
/// ```python
/// @router.get("/charges")
/// async def charges(session=Depends(get_session)):
///     return (await session.execute(select(Charge))).scalars().all()
/// ```
///
/// Use instead:
/// ```python
/// @router.get("/charges")
/// async def charges(session=Depends(get_session)):
///     return await billing.charges(session)
/// ```
///
/// ## Options
/// - `lint.nuff.boundary-modules`
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "0.4.0", category = Category::Restriction)]
pub(crate) struct RouteDatabaseCall {
    name: String,
}

impl Violation for RouteDatabaseCall {
    #[derive_message_formats]
    fn message(&self) -> String {
        let RouteDatabaseCall { name } = self;
        format!("`{name}` reaches the database from the boundary; call a service instead")
    }
}

/// NUF008
pub(crate) fn route_database_call(checker: &Checker, call: &ExprCall) {
    let Some(module) = checker.module.qualified_name() else {
        return;
    };
    if !checker.settings().nuff.is_boundary(module) {
        return;
    }
    if let Expr::Attribute(ExprAttribute { value, attr, .. }) = call.func.as_ref() {
        if value
            .as_name_expr()
            .is_some_and(|name| name.id.as_str() == "session")
            && SESSION_METHODS.contains(&attr.as_str())
        {
            checker.report_diagnostic(
                RouteDatabaseCall {
                    name: format!("session.{attr}"),
                },
                call.func.range(),
            );
            return;
        }
    }
    let Some(qualified_name) = checker.semantic().resolve_qualified_name(&call.func) else {
        return;
    };
    let name = qualified_name.to_string();
    if STATEMENTS.contains(&name.as_str()) {
        checker.report_diagnostic(RouteDatabaseCall { name }, call.func.range());
    }
}
