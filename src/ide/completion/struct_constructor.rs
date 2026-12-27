use cairo_lang_defs::ids::LanguageElementId;
use cairo_lang_filesystem::span::TextPosition;
use cairo_lang_semantic::db::SemanticGroup;
use cairo_lang_semantic::items::function_with_body::{
    FunctionWithBodySemantic, SemanticExprLookup,
};
use cairo_lang_semantic::items::structure::StructSemantic;
use cairo_lang_semantic::lookup_item::LookupItemEx;
use cairo_lang_semantic::lsp_helpers::LspHelpers;
use cairo_lang_syntax::node::ast::ExprStructCtorCall;
use cairo_lang_syntax::node::kind::SyntaxKind;
use cairo_lang_syntax::node::{TypedSyntaxNode, ast};
use lsp_types::{CompletionItem, CompletionItemKind, CompletionItemLabelDetails};

use crate::ide::completion::helpers::span::get_range_and_text_before_cursor;
use crate::ide::completion::{CompletionItemOrderable, CompletionRelevance};
use crate::ide::format::types::format_type;
use crate::lang::analysis_context::AnalysisContext;
use crate::lang::db::AnalysisDatabase;
use crate::lang::text_matching::text_matches;
use crate::lang::visibility::peek_visible_in_with_edition;

/// Discovers struct members missing in the constructor call and returns completions containing
/// their names with type hints.
pub fn struct_constructor_completions<'db>(
    db: &'db AnalysisDatabase,
    ctx: &AnalysisContext<'db>,
    cursor: TextPosition,
) -> Vec<CompletionItemOrderable> {
    struct_constructor_completions_ex(db, ctx, cursor).unwrap_or_default()
}

fn struct_constructor_completions_ex<'db>(
    db: &'db AnalysisDatabase,
    ctx: &AnalysisContext<'db>,
    cursor: TextPosition,
) -> Option<Vec<CompletionItemOrderable>> {
    // Member names are only valid in member name position. When the cursor is inside a member's
    // value, e.g. `MyStruct { a: <caret> }`, it is in a regular expression, which other
    // completion providers handle.
    let constructor = ctx
        .node
        .ancestor_of_kinds(db, &[SyntaxKind::ExprStructCtorCall, SyntaxKind::StructArgExpr])
        .and_then(|node| ExprStructCtorCall::cast(db, node))?;
    let module_id = ctx.module_id;
    let lookup_item_id = ctx.lookup_item_id?;
    let function_id = lookup_item_id.function_with_body()?;
    let importables = db.visible_importables_from_module(ctx.module_id)?;

    let already_present_members = constructor
        .arguments(db)
        .arguments(db)
        .elements(db)
        .filter_map(|member| match member {
            ast::StructArg::StructArgSingle(struct_arg_single) => {
                let identifier = struct_arg_single.identifier(db);
                // The member being typed is not present yet.
                (identifier.as_syntax_node() != ctx.node)
                    .then(|| identifier.token(db).as_syntax_node().get_text(db).to_string())
            }
            // although tail covers all remaining unspecified members, we still want to show them in
            // completion.
            ast::StructArg::StructArgTail(_) => None,
        })
        .collect::<Vec<_>>();

    // The member name typed before the cursor, e.g. `al` in `MyStruct { al<caret>pha }`.
    let typed = ctx
        .node
        .ancestor_of_type::<ast::StructArgSingle>(db)
        .map(|arg| arg.identifier(db).as_syntax_node())
        .filter(|identifier| *identifier == ctx.node)
        .and_then(|identifier| get_range_and_text_before_cursor(db, identifier, cursor))
        .map(|(_, text)| text)
        .unwrap_or_default();

    let constructor_expr_id =
        db.lookup_expr_by_ptr(function_id, constructor.stable_ptr(db).into()).ok()?;

    let semantic_db: &dyn SemanticGroup = db;
    let semantic_expr = semantic_db.expr_semantic(function_id, constructor_expr_id);

    let cairo_lang_semantic::Expr::StructCtor(constructor_semantic_expr) = semantic_expr else {
        return None;
    };

    let struct_parent_module_id =
        constructor_semantic_expr.concrete_struct_id.struct_id(db).parent_module(db);

    let struct_members =
        db.concrete_struct_members(constructor_semantic_expr.concrete_struct_id).ok()?;

    // If any field is not visible this struct is unconstructable anyway, don't propose completions.
    if !struct_members.values().all(|data| {
        peek_visible_in_with_edition(db, data.visibility, struct_parent_module_id, module_id)
    }) {
        return None;
    }

    let completions = struct_members
        .iter()
        .filter_map(|(name, data)| {
            if already_present_members.contains(&name.to_string(db))
                || !text_matches(name.to_string(db), typed)
            {
                None
            } else {
                Some(CompletionItemOrderable {
                    item: CompletionItem {
                        label: name.to_string(db),
                        label_details: Some(CompletionItemLabelDetails {
                            description: Some(format_type(db, data.ty, &importables, None)),
                            detail: None,
                        }),
                        kind: Some(CompletionItemKind::VALUE),
                        ..Default::default()
                    },
                    relevance: CompletionRelevance::High,
                })
            }
        })
        .collect::<Vec<_>>();

    if completions.is_empty() { None } else { Some(completions) }
}
