use std::sync::Arc;

use cairo_lang_defs::ids::{GenericTypeId, ModuleId, ModuleItemId, TraitId};
use cairo_lang_defs::ids::{ImportableId, LanguageElementId, NamedLanguageElementId};
use cairo_lang_filesystem::ids::{CrateId, CrateLongId, SmolStrId};
use cairo_lang_semantic::diagnostic::{NotFoundItemType, SemanticDiagnostics};
use cairo_lang_semantic::items::constant::ConstantSemantic;
use cairo_lang_semantic::items::enm::EnumSemantic;
use cairo_lang_semantic::items::functions::GenericFunctionId;
use cairo_lang_semantic::items::imp::ImplSemantic;
use cairo_lang_semantic::items::module::ModuleSemantic;
use cairo_lang_semantic::items::trt::TraitSemantic;
use cairo_lang_semantic::lsp_helpers::LspHelpers;
use cairo_lang_semantic::resolve::{ResolvedConcreteItem, ResolvedGenericItem};
use cairo_lang_semantic::{ConcreteTypeId, TypeLongId};
use cairo_lang_syntax::node::TypedSyntaxNode;
use cairo_lang_syntax::node::ast::{
    GenericParamImplNamed, ItemImpl, ItemImplAlias, ItemTypeAlias, PathSegment,
};
use cairo_lang_syntax::node::kind::SyntaxKind;
use cairo_lang_utils::OptionFrom;
use cairo_lang_utils::ordered_hash_map::OrderedHashMap;
use itertools::Itertools;
use lsp_types::{CompletionItem, CompletionItemKind, CompletionItemLabelDetails, InsertTextFormat};

use super::helpers::completion_kind::resolved_generic_item_completion_kind;
use crate::ide::completion::helpers::binary_expr::dot_rhs::dot_expr_rhs;
use crate::ide::completion::helpers::formatting::{
    format_enum_variant, generate_abbreviated_signature,
};
use crate::ide::completion::helpers::item::{
    CompletionItemOrderable, ImportableCompletionItem, ImportableCompletionItemHashable,
    get_item_relevance,
};
use crate::ide::completion::helpers::snippets::TypedSnippet;
use crate::ide::completion::resolve_typed_segments;
use crate::ide::format::types::format_type;
use crate::lang::analysis_context::AnalysisContext;
use crate::lang::db::AnalysisDatabase;
use crate::lang::text_matching::text_matches;
use crate::lang::visibility::peek_visible_in_with_edition;

/// Proposes importable items whose full path ends with the typed text.
///
/// "Suffix" refers to the typed text being matched against the **end** of known importable paths:
/// e.g. typing `ArrayTrait` surfaces `core::array::ArrayTrait` as a candidate to import.
/// Used by [`macro_call`] for filtering completions by importable kind.
pub fn importable_path_suffix_completions<'db>(
    db: &'db AnalysisDatabase,
    ctx: &'db AnalysisContext<'db>,
    was_node_corrected: bool,
) -> Vec<ImportableCompletionItem<'db>> {
    let Some(importables) =
        get_importables_for_path_suffix_completions(db, ctx, was_node_corrected)
    else {
        return Default::default();
    };
    let Some((typed_segments, last_typed_segment)) = resolve_typed_segments(db, ctx, false) else {
        return Default::default();
    };
    let current_crate = ctx.module_id.owning_crate(db);

    importables
        .iter()
        .filter_map(|(importable, path_str)| {
            ImportableCompletionItem::get_completion_item_for_importable(
                db,
                ctx,
                importable,
                current_crate,
                path_str,
                typed_segments.clone(),
                last_typed_segment,
            )
        })
        .unique_by(|completion| ImportableCompletionItemHashable(completion.clone()))
        .collect()
}

/// Proposes completions for an unresolved path expression. Combines two strategies:
///
/// - **Importable suffix match**: the typed text is matched against the end of known importable
///   paths, surfacing items that can be imported. e.g. typing `ArrayTrait` surfaces
///   `core::array::ArrayTrait`.
///
/// - **Trait/impl item expansion** (expression blocks only): when the cursor is directly after
///   `::`, e.g. `MyTrait::<caret>`, proposes bare `item_name` completions for all items of
///   traits/impls whose path matches the typed prefix.
///
/// On the aliased path of an impl alias, only impls and the modules leading to them are proposed.
/// On the trait path of an impl bound, only traits and the modules leading to them are proposed.
pub fn path_suffix_completions<'db>(
    db: &'db AnalysisDatabase,
    ctx: &'db AnalysisContext<'db>,
    was_node_corrected: bool,
) -> Vec<CompletionItemOrderable> {
    let Some(importables) =
        get_importables_for_path_suffix_completions(db, ctx, was_node_corrected)
    else {
        return Default::default();
    };
    let impl_alias = impl_alias_at_path(db, ctx);
    let is_on_type_clause = is_on_type_clause_path(db, ctx);
    let is_on_trait_bound = is_on_trait_bound_path(db, ctx);
    let Some((typed_segments, last_typed_segment)) = resolve_typed_segments(
        db,
        ctx,
        impl_alias.is_some() || is_on_type_clause || is_on_trait_bound,
    ) else {
        return Default::default();
    };
    let current_crate = ctx.module_id.owning_crate(db);

    let mut result: Vec<CompletionItemOrderable> = importables
        .iter()
        .filter(|(importable, _)| {
            impl_alias.as_ref().is_none_or(|alias| is_allowed_in_impl_alias(db, importable, alias))
        })
        .filter(|(importable, _)| !is_on_type_clause || is_allowed_in_type_clause(importable))
        .filter(|(importable, _)| !is_on_trait_bound || is_allowed_in_trait_bound(importable))
        .filter_map(|(importable, path_str)| {
            ImportableCompletionItem::get_completion_item_for_importable(
                db,
                ctx,
                importable,
                current_crate,
                path_str,
                typed_segments.clone(),
                last_typed_segment,
            )
        })
        .unique_by(|completion| ImportableCompletionItemHashable(completion.clone()))
        .map(|item| item.item)
        .collect();

    // In expression blocks, when the cursor is after `::` with non-empty preceding segments
    // (including when the user has already typed a partial segment), propose bare item names
    // from traits/impls whose path matches.
    if ctx.node.ancestor_of_kind(db, SyntaxKind::ExprBlock).is_some() && !typed_segments.is_empty()
    {
        extend_with_trait_items_for_matching_paths(
            db,
            ctx,
            &importables,
            &typed_segments,
            &last_typed_segment.to_string(db),
            current_crate,
            &mut result,
        );
    }

    result
}

/// Proposes completions for the next segment of a resolvable path.
///
/// "Prefix" means the typed path is successfully resolved as the beginning of a longer path,
/// and this function returns what can legally follow it. e.g. typing `core::array::` resolves
/// that module and proposes its members. Only members whose name matches `typed` are proposed.
pub fn path_prefix_completions<'db>(
    db: &'db AnalysisDatabase,
    ctx: &AnalysisContext<'db>,
    segments: Vec<PathSegment<'db>>,
    typed: &str,
) -> Option<Vec<CompletionItemOrderable>> {
    let is_current_scope = segments.len() == 1;
    let mut resolver = ctx.resolver(db);

    let mut diagnostics = SemanticDiagnostics::new(ctx.module_id);
    let item = resolver
        .resolve_concrete_path(&mut diagnostics, segments, NotFoundItemType::Identifier)
        .ok()?;

    let current_crate = ctx.module_id.owning_crate(db);

    Some(match item {
        ResolvedConcreteItem::Module(module_id) => module_id
            .module_data(db)
            .ok()?
            .items(db)
            .iter()
            .filter(|item| text_matches(item.name(db).to_string(db), typed))
            .filter_map(|item| {
                let resolved_item = ResolvedGenericItem::from_module_item(db, *item).ok()?;
                let item_info = db.module_item_info_by_name(module_id, item.name(db)).ok()??;
                let crate_id = module_id.owning_crate(db);

                peek_visible_in_with_edition(db, item_info.visibility, module_id, ctx.module_id)
                    .then(|| CompletionItemOrderable {
                        item: CompletionItem {
                            label: item.name(db).to_string(db),
                            label_details: Some(CompletionItemLabelDetails {
                                description: module_item_completion_detail(
                                    db,
                                    *item,
                                    ctx.module_id,
                                ),
                                detail: None,
                            }),
                            kind: Some(resolved_generic_item_completion_kind(resolved_item)),
                            ..CompletionItem::default()
                        },
                        relevance: get_item_relevance(
                            is_current_scope,
                            crate_id == current_crate,
                            *crate_id.long(db) == CrateLongId::core(db),
                        ),
                    })
            })
            .collect(),
        ResolvedConcreteItem::Trait(item) | ResolvedConcreteItem::SelfTrait(item) => {
            let trait_id = item.trait_id(db);
            let crate_id = trait_id.parent_module(db).owning_crate(db);
            trait_items_prefix_completions(
                db,
                ctx,
                trait_id,
                typed,
                is_current_scope,
                current_crate,
                crate_id,
            )
        }
        ResolvedConcreteItem::Impl(item) => item
            .concrete_trait(db)
            .map(|concrete_trait| {
                let trait_id = concrete_trait.trait_id(db);
                let crate_id = trait_id.parent_module(db).owning_crate(db);
                trait_items_prefix_completions(
                    db,
                    ctx,
                    trait_id,
                    typed,
                    is_current_scope,
                    current_crate,
                    crate_id,
                )
            })
            .unwrap_or_default(),
        ResolvedConcreteItem::Type(ty) => match ty.long(db) {
            TypeLongId::Concrete(ConcreteTypeId::Enum(enum_id)) => db
                .enum_variants(enum_id.enum_id(db))
                .cloned()
                .unwrap_or_default()
                .iter()
                .filter(|(name, _)| text_matches(name.to_string(db), typed))
                .map(|(name, variant_id)| {
                    let formatted_enum_variant =
                        format_enum_variant(db, &enum_id.enum_id(db), variant_id);

                    let crate_id = enum_id.enum_id(db).parent_module(db).owning_crate(db);
                    CompletionItemOrderable {
                        item: CompletionItem {
                            label: name.to_string(db),
                            label_details: Some(CompletionItemLabelDetails {
                                description: formatted_enum_variant,
                                detail: None,
                            }),
                            kind: Some(CompletionItemKind::ENUM_MEMBER),
                            ..CompletionItem::default()
                        },
                        relevance: get_item_relevance(
                            is_current_scope,
                            crate_id == current_crate,
                            *crate_id.long(db) == CrateLongId::core(db),
                        ),
                    }
                })
                .collect(),
            _ => vec![],
        },
        _ => vec![],
    })
}

/// Returns the impl alias whose aliased path is under the cursor, e.g. `impl A = <caret>;`.
fn impl_alias_at_path<'db>(
    db: &'db AnalysisDatabase,
    ctx: &AnalysisContext<'db>,
) -> Option<ItemImplAlias<'db>> {
    let impl_alias = ctx.node.ancestor_of_type::<ItemImplAlias>(db)?;
    // Nothing typed yet, the cursor is right after `=`.
    let is_after_eq = ctx.node == impl_alias.eq(db).as_syntax_node();
    // Generic args of the aliased impl (e.g. `impl A = B<<caret>>;`) are not impls.
    let is_in_generic_args = ctx.node.ancestor_of_kind(db, SyntaxKind::GenericArgs).is_some();
    let is_on_impl_path = !is_in_generic_args
        && impl_alias.impl_path(db).as_syntax_node().is_ancestor_or_self(db, &ctx.node);

    (is_after_eq || is_on_impl_path).then_some(impl_alias)
}

/// Returns `true` if the cursor is on the type of a type clause, e.g. `let a: <caret>` or
/// `fn f() -> <caret>`, or on the aliased type, e.g. `type A = <caret>;`. Also matches when the
/// cursor is on a tuple element of such a type, e.g. `let a: (u8, <caret>)`.
pub fn is_on_type_clause_path<'db>(db: &'db AnalysisDatabase, ctx: &AnalysisContext<'db>) -> bool {
    // With nothing typed yet, the cursor is on the clause's `:` or `->`, or on the alias's `=`.
    let node = ctx.node.ancestor_of_kind(db, SyntaxKind::ExprPath).unwrap_or(ctx.node);
    // Tuple types are made of types, so climb up to the outermost tuple.
    let node = node
        .ancestors(db)
        .take_while(|ancestor| {
            matches!(
                ancestor.kind(db),
                SyntaxKind::ExprList
                    | SyntaxKind::ExprListParenthesized
                    | SyntaxKind::ExprParenthesized
            )
        })
        .last()
        .unwrap_or(node);

    let Some(parent) = node.parent(db) else { return false };
    match parent.kind(db) {
        SyntaxKind::TypeClause | SyntaxKind::ReturnTypeClause => true,
        SyntaxKind::ItemTypeAlias => {
            let alias = ItemTypeAlias::from_syntax_node(db, parent);
            node == alias.ty(db).as_syntax_node() || node == alias.eq(db).as_syntax_node()
        }
        _ => false,
    }
}

/// Returns `true` if `importable` is a type or a module/crate/trait/impl leading to one.
fn is_allowed_in_type_clause(importable: &ImportableId) -> bool {
    matches!(
        importable,
        ImportableId::Submodule(_)
            | ImportableId::Crate(_)
            | ImportableId::Trait(_)
            | ImportableId::Impl(_)
            | ImportableId::Struct(_)
            | ImportableId::Enum(_)
            | ImportableId::ExternType(_)
            | ImportableId::TypeAlias(_)
    )
}

/// Returns `true` if the cursor is on the trait path of an impl bound, e.g. `+<caret>`,
/// `impl I: <caret>` or `-<caret>`. Generic args of the bound (e.g. `+Drop<<caret>>`) are not
/// matched, as they take types.
pub fn is_on_trait_bound_path<'db>(db: &'db AnalysisDatabase, ctx: &AnalysisContext<'db>) -> bool {
    // With nothing typed yet, the cursor is on the bound's `+`, `:` or `-`.
    let node = ctx.node.ancestor_of_kind(db, SyntaxKind::ExprPath).unwrap_or(ctx.node);

    let Some(parent) = node.parent(db) else { return false };
    match parent.kind(db) {
        SyntaxKind::GenericParamImplAnonymous | SyntaxKind::GenericParamNegativeImpl => true,
        SyntaxKind::GenericParamImplNamed => {
            let param = GenericParamImplNamed::from_syntax_node(db, parent);
            node == param.trait_path(db).as_syntax_node()
                || node == param.colon(db).as_syntax_node()
        }
        _ => false,
    }
}

/// Returns `true` if `importable` is a trait or a module/crate leading to one.
fn is_allowed_in_trait_bound(importable: &ImportableId) -> bool {
    matches!(
        importable,
        ImportableId::Submodule(_) | ImportableId::Crate(_) | ImportableId::Trait(_)
    )
}

/// Returns `true` if `importable` is a module, crate or impl other than the one being defined.
fn is_allowed_in_impl_alias<'db>(
    db: &'db AnalysisDatabase,
    importable: &ImportableId<'db>,
    impl_alias: &ItemImplAlias<'db>,
) -> bool {
    match importable {
        ImportableId::Submodule(_) | ImportableId::Crate(_) => true,
        // Excludes the impl containing an associated impl alias.
        ImportableId::Impl(id) => impl_alias
            .as_syntax_node()
            .ancestor_of_type::<ItemImpl>(db)
            .is_none_or(|item_impl| item_impl.stable_ptr(db) != id.stable_ptr(db)),
        ImportableId::ImplAlias(id) => id.stable_ptr(db) != impl_alias.stable_ptr(db),
        _ => false,
    }
}

fn get_importables_for_path_suffix_completions<'db>(
    db: &'db AnalysisDatabase,
    ctx: &AnalysisContext<'db>,
    was_node_corrected: bool,
) -> Option<Arc<OrderedHashMap<ImportableId<'db>, String>>> {
    if ctx.node.ancestor_of_kind(db, SyntaxKind::Attribute).is_none()
        && dot_expr_rhs(db, &ctx.node, was_node_corrected).is_none()
        && ctx.node.ancestor_of_kind(db, SyntaxKind::PatternEnum).is_none()
    {
        db.visible_importables_from_module(ctx.module_id)
    } else {
        None
    }
}

fn module_item_completion_detail<'db>(
    db: &'db AnalysisDatabase,
    item: ModuleItemId<'db>,
    ctx_module_id: ModuleId<'db>,
) -> Option<String> {
    if let ModuleItemId::Constant(constant_id) = item
        && let Ok(constant) = db.constant_semantic_data(constant_id)
        && let Some(importables) = db.visible_importables_from_module(ctx_module_id)
    {
        Some(format_type(db, constant.ty(), &importables, None))
    } else if let Some(generic_type_id) = GenericTypeId::option_from(item) {
        Some(generic_type_id.format(db))
    } else if let Some(generic_function_id) = GenericFunctionId::option_from(item)
        && let Ok(signature) = generic_function_id.generic_signature(db)
    {
        let abbreviated_signature = generate_abbreviated_signature(db, signature, None);
        Some(abbreviated_signature)
    } else {
        None
    }
}

/// Generates prefix completion items for items (functions, types, constants) of a trait whose
/// name matches `typed`.
fn trait_items_prefix_completions<'db>(
    db: &'db AnalysisDatabase,
    ctx: &AnalysisContext<'db>,
    trait_id: TraitId<'db>,
    typed: &str,
    is_current_scope: bool,
    current_crate: CrateId<'db>,
    crate_id: CrateId<'db>,
) -> Vec<CompletionItemOrderable> {
    let relevance = get_item_relevance(
        is_current_scope,
        crate_id == current_crate,
        *crate_id.long(db) == CrateLongId::core(db),
    );

    let functions = db
        .trait_functions(trait_id)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|(name, _)| text_matches(name.to_string(db), typed))
        .map(|(name, trait_function_id)| {
            let name_str = name.to_string(db);
            let signature = db.trait_function_signature(trait_function_id).ok();
            let snippet = signature
                .map(|sig| TypedSnippet::function_call(db, ctx, &name_str, sig, Some(trait_id)));
            let label = if snippet.is_some() { format!("{}(...)", name_str) } else { name_str };
            CompletionItemOrderable {
                item: CompletionItem {
                    label,
                    insert_text: snippet.clone().map(|s| s.lsp_snippet),
                    insert_text_format: snippet.clone().map(|_| InsertTextFormat::SNIPPET),
                    label_details: Some(CompletionItemLabelDetails {
                        detail: None,
                        description: snippet.and_then(|s| s.type_hint),
                    }),
                    kind: Some(CompletionItemKind::FUNCTION),
                    ..CompletionItem::default()
                },
                relevance,
            }
        });

    let types = db
        .trait_types(trait_id)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|(name, _)| text_matches(name.to_string(db), typed))
        .map(|(name, _)| CompletionItemOrderable {
            item: CompletionItem {
                label: name.to_string(db),
                label_details: Some(CompletionItemLabelDetails { detail: None, description: None }),
                kind: Some(CompletionItemKind::CLASS),
                ..CompletionItem::default()
            },
            relevance,
        });

    let constants = db
        .trait_constants(trait_id)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|(name, _)| text_matches(name.to_string(db), typed))
        .map(|(name, trait_constant_id)| {
            let description = db.trait_constant_type(trait_constant_id).ok().and_then(|ty| {
                db.visible_importables_from_module(ctx.module_id)
                    .map(|importables| format_type(db, ty, &importables, None))
            });
            CompletionItemOrderable {
                item: CompletionItem {
                    label: name.to_string(db),
                    label_details: Some(CompletionItemLabelDetails { detail: None, description }),
                    kind: Some(CompletionItemKind::CONSTANT),
                    ..CompletionItem::default()
                },
                relevance,
            }
        });

    // Only types are allowed in type positions, e.g. `fn f() -> Self::<caret>`.
    if is_on_type_clause_path(db, ctx) {
        return types.collect();
    }

    functions.chain(types).chain(constants).collect()
}

/// For each trait or impl in `importables` whose path ends with `typed_segments`, extends
/// `result` with completion items for that trait's items (functions, types, constants) matching
/// `typed`.
fn extend_with_trait_items_for_matching_paths<'db>(
    db: &'db AnalysisDatabase,
    ctx: &'db AnalysisContext<'db>,
    importables: &OrderedHashMap<ImportableId<'db>, String>,
    typed_segments: &[SmolStrId<'db>],
    typed: &str,
    current_crate: CrateId<'db>,
    result: &mut Vec<CompletionItemOrderable>,
) {
    for (importable, item_path) in importables.iter() {
        let trait_id = match importable {
            ImportableId::Trait(trait_id) => *trait_id,
            ImportableId::Impl(impl_id) => {
                let Some(trait_id) = db.impl_def_trait(*impl_id).ok() else { continue };
                trait_id
            }
            _ => continue,
        };

        let path_segments: Vec<&str> = item_path.split("::").collect();

        // The typed segments must match the last N segments of the path (suffix match).
        if typed_segments.len() > path_segments.len() {
            continue;
        }
        let path_suffix = &path_segments[path_segments.len() - typed_segments.len()..];
        let matches = path_suffix
            .iter()
            .zip(typed_segments.iter())
            .all(|(ps, ts)| *ps == ts.to_string(db).as_str());
        if !matches {
            continue;
        }

        let crate_id = trait_id.parent_module(db).owning_crate(db);
        result.extend(trait_items_prefix_completions(
            db,
            ctx,
            trait_id,
            typed,
            true,
            current_crate,
            crate_id,
        ));
    }
}
