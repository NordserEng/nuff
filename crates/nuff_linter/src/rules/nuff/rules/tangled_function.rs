use nuff_macros::{ViolationMetadata, derive_message_formats};
use nuff_python_ast::visitor::{self, Visitor};
use nuff_python_ast::{Comprehension, ElifElseClause, Expr, MatchCase, Stmt, StmtFunctionDef};

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;

/// ## What it does
/// Checks for a function that touches a name `session` and makes more decisions than
/// `lint.nuff.max-decisions` allows. A decision is an `if` or `elif`, a conditional expression, a
/// `while`, a `match` case or a comprehension's filter.
///
/// ## Why is this bad?
/// A function that reads or writes the database and decides at the same time can only be tested
/// against a database, once per branch. Its decisions belong in a pure function that takes the rows
/// as typed values, which a test calls directly; the function that holds the session reads, asks it,
/// and writes.
///
/// ## Options
/// - `lint.nuff.max-decisions`
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "0.4.0", category = Category::Restriction)]
pub(crate) struct TangledFunction {
    name: String,
    decisions: usize,
}

impl Violation for TangledFunction {
    #[derive_message_formats]
    fn message(&self) -> String {
        let TangledFunction { name, decisions } = self;
        format!(
            "`{name}` touches the session and makes {decisions} decisions; move them into a rule"
        )
    }
}

/// NUF009
pub(crate) fn tangled_function(checker: &Checker, function_def: &StmtFunctionDef) {
    let mut counter = DecisionCounter::default();
    counter.visit_body(&function_def.body);
    if counter.touches_session && counter.decisions > checker.settings().nuff.max_decisions {
        checker.report_diagnostic(
            TangledFunction {
                name: function_def.name.to_string(),
                decisions: counter.decisions,
            },
            function_def.name.range,
        );
    }
}

#[derive(Default)]
struct DecisionCounter {
    decisions: usize,
    touches_session: bool,
}

impl<'a> Visitor<'a> for DecisionCounter {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        if matches!(stmt, Stmt::If(_) | Stmt::While(_)) {
            self.decisions += 1;
        }
        visitor::walk_stmt(self, stmt);
    }

    fn visit_elif_else_clause(&mut self, clause: &'a ElifElseClause) {
        if clause.test.is_some() {
            self.decisions += 1;
        }
        visitor::walk_elif_else_clause(self, clause);
    }

    fn visit_match_case(&mut self, match_case: &'a MatchCase) {
        self.decisions += 1;
        visitor::walk_match_case(self, match_case);
    }

    fn visit_comprehension(&mut self, comprehension: &'a Comprehension) {
        self.decisions += comprehension.ifs.len();
        visitor::walk_comprehension(self, comprehension);
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        match expr {
            Expr::If(_) => self.decisions += 1,
            Expr::Name(name) if name.id.as_str() == "session" => self.touches_session = true,
            _ => {}
        }
        visitor::walk_expr(self, expr);
    }
}
