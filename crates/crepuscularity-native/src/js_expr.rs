//! Shared JavaScript expression rewriting for generated framework templates.
//!
//! Keep the module entry point while using the scope-aware lexical implementation.

use crate::ir::ViewStyle;
pub(crate) use crate::scoped_expression::scope_expr;
use crate::scoped_expression::LocalBinding;

/// Forwarded text sees only its original loops, retaining their generated aliases.
pub(crate) fn text_locals<'a>(
    style: Option<&ViewStyle>,
    locals: &'a [LocalBinding],
) -> &'a [LocalBinding] {
    style
        .and_then(|style| style.text_scope_depth)
        .and_then(|depth| locals.get(..depth))
        .unwrap_or(locals)
}
