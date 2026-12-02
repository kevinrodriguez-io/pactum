use proc_macro2::TokenStream;
use quote::quote;
use syn::{Ident, Path};

use super::parse::is_option;
use super::{companion_path, Check, FieldInfo, Norm};

pub(crate) fn normalize_fields(fields: &[FieldInfo], krate: &Path) -> TokenStream {
    let mut stmts = Vec::new();
    for field in fields {
        if field.skipped {
            continue;
        }
        let Some(access) = field.member_access() else {
            continue;
        };
        stmts.push(normalize_value(
            &access,
            is_option(&field.ty),
            &field.norms,
            &field.checks,
            false,
            krate,
        ));
    }
    quote! { #(#stmts)* }
}

pub(crate) fn normalize_binding_fields(
    fields: &[FieldInfo],
    idents: &[Ident],
    krate: &Path,
) -> TokenStream {
    let mut stmts = Vec::new();
    for (field, ident) in fields.iter().zip(idents) {
        if field.skipped {
            continue;
        }
        stmts.push(normalize_value(
            &quote! { #ident },
            is_option(&field.ty),
            &field.norms,
            &field.checks,
            true,
            krate,
        ));
    }
    quote! { #(#stmts)* }
}

#[allow(clippy::too_many_lines)]
pub(crate) fn normalize_value(
    access: &TokenStream,
    is_opt: bool,
    norms: &[Norm],
    checks: &[Check],
    already_mut_ref: bool,
    krate: &Path,
) -> TokenStream {
    let mut stmts = Vec::new();
    let mut_place = if already_mut_ref {
        quote! { #access }
    } else {
        quote! { &mut #access }
    };

    // 1. Run #[norm(...)] first (non-clamp, clamp, with, norm(rule = ...))
    for norm in norms {
        let stmt = norm_one_stmt(norm, access, &mut_place, is_opt, already_mut_ref, krate);
        stmts.push(stmt);
    }

    // 2. Run rule normalizers referenced from #[check(rule = ...)]
    for check in checks {
        if let Check::Rule(path) = check {
            let norm_fn = companion_path(path, "pactum_norm");
            if is_opt {
                let inner = if already_mut_ref {
                    quote! { *#access }
                } else {
                    quote! { #access }
                };
                stmts.push(quote! {
                    if let ::core::option::Option::Some(ref mut __rule) = #inner {
                        #norm_fn(__rule);
                    }
                });
            } else {
                stmts.push(quote! {
                    #norm_fn(&mut *#mut_place);
                });
            }
        }
    }

    // 3. Run element/value normalizers inside each(...) and values(...)
    for check in checks {
        match check {
            Check::Each {
                norms: elem_norms,
                checks: elem_checks,
            } => {
                let elem_body = normalize_value(
                    &quote! { __elem },
                    false,
                    elem_norms,
                    elem_checks,
                    true,
                    krate,
                );
                if !elem_body.is_empty() {
                    if is_opt {
                        let inner = if already_mut_ref {
                            quote! { *#access }
                        } else {
                            quote! { #access }
                        };
                        stmts.push(quote! {
                            if let ::core::option::Option::Some(ref mut __list) = #inner {
                                for __elem in __list.iter_mut() {
                                    #elem_body
                                }
                            }
                        });
                    } else {
                        stmts.push(quote! {
                            for __elem in (#mut_place).iter_mut() {
                                #elem_body
                            }
                        });
                    }
                }
            }
            Check::Values {
                norms: val_norms,
                checks: val_checks,
            } => {
                let val_body = normalize_value(
                    &quote! { __val },
                    false,
                    val_norms,
                    val_checks,
                    true,
                    krate,
                );
                if !val_body.is_empty() {
                    if is_opt {
                        let inner = if already_mut_ref {
                            quote! { *#access }
                        } else {
                            quote! { #access }
                        };
                        stmts.push(quote! {
                            if let ::core::option::Option::Some(ref mut __map) = #inner {
                                for (_, __val) in __map.iter_mut() {
                                    #val_body
                                }
                            }
                        });
                    } else {
                        stmts.push(quote! {
                            for (_, __val) in (#mut_place).iter_mut() {
                                #val_body
                            }
                        });
                    }
                }
            }
            _ => {}
        }
    }

    // 4. Recurse into nested models
    let has_nested = checks
        .iter()
        .any(|c| matches!(c, Check::Nested | Check::AsyncNested));
    if has_nested || stmts.is_empty() {
        let target = if already_mut_ref {
            quote! { (*#access) }
        } else {
            quote! { (#access) }
        };
        stmts.push(quote! {
            {
                #[allow(unused_imports)]
                use #krate::Normalize as _;
                #target.normalize();
            }
        });
    }

    quote! { #(#stmts)* }
}

fn norm_one_stmt(
    norm: &Norm,
    access: &TokenStream,
    mut_place: &TokenStream,
    is_opt: bool,
    already_mut_ref: bool,
    krate: &Path,
) -> TokenStream {
    let call_on_v = match norm {
        Norm::Trim => quote! { #krate::trim(__v); },
        Norm::Lowercase => quote! { #krate::lowercase(__v); },
        Norm::Uppercase => quote! { #krate::uppercase(__v); },
        Norm::StripWhitespace => quote! { #krate::strip_whitespace(__v); },
        Norm::Clamp { min, max } => quote! { #krate::ClampNum::clamp_in_place(__v, #min, #max); },
        Norm::With(expr) => quote! { (#expr)(__v); },
        Norm::Rule(path) => {
            let norm_fn = companion_path(path, "pactum_norm");
            quote! { #norm_fn(__v); }
        }
    };
    if is_opt {
        let inner = if already_mut_ref {
            quote! { *#access }
        } else {
            quote! { #access }
        };
        quote! {
            if let ::core::option::Option::Some(ref mut __v) = #inner {
                #call_on_v
            }
        }
    } else {
        quote! {
            {
                let __v = &mut *#mut_place;
                #call_on_v
            }
        }
    }
}
