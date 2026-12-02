use pactum_syntax::{expand_define_rule, expand_model, expand_rule_attr};
use quote::quote;
use syn::{DeriveInput, ItemFn};

fn expand_model_err(tokens: proc_macro2::TokenStream) -> String {
    let input: DeriveInput = syn::parse2(tokens).expect("valid DeriveInput");
    expand_model(input, "::pactum")
        .expect_err("expected expand_model to fail")
        .to_string()
}

fn expand_model_ok(tokens: proc_macro2::TokenStream) -> String {
    let input: DeriveInput = syn::parse2(tokens).expect("valid DeriveInput");
    expand_model(input, "::pactum")
        .expect("expected expand_model to succeed")
        .to_string()
}

#[test]
fn model_unknown_pactum_option() {
    let err = expand_model_err(quote! {
        #[pactum(unknown_opt = Foo)]
        struct User {
            name: String,
        }
    });
    assert!(
        err.contains("unknown #[pactum(...)] option `unknown_opt`"),
        "got: {err}"
    );
}

#[test]
fn model_unknown_scope_argument() {
    let err = expand_model_err(quote! {
        #[pactum(scope(server, bogus = Foo))]
        struct User {
            name: String,
        }
    });
    assert!(
        err.contains("unknown scope(...) argument `bogus`"),
        "got: {err}"
    );
}

#[test]
fn model_unknown_norm_and_check() {
    let norm_err = expand_model_err(quote! {
        struct User {
            #[norm(not_a_real_norm)]
            name: String,
        }
    });
    assert!(norm_err.contains("unknown norm"), "got: {norm_err}");

    let check_err = expand_model_err(quote! {
        struct User {
            #[check(not_a_real_check)]
            name: String,
        }
    });
    assert!(check_err.contains("unknown check"), "got: {check_err}");
}

#[test]
fn model_rejects_typos_negative_usize_and_misplaced_attrs() {
    let typo_err = expand_model_err(quote! {
        struct User {
            #[check(string(min_len = 5))]
            name: String,
        }
    });
    assert!(typo_err.contains("unknown argument `min_len`"), "got: {typo_err}");

    let neg_err = expand_model_err(quote! {
        struct User {
            #[check(string(min = -1))]
            name: String,
        }
    });
    assert!(
        neg_err.contains("non-negative integer literal"),
        "got: {neg_err}"
    );

    let inv_err = expand_model_err(quote! {
        struct User {
            #[check(number(min = 10, max = 5))]
            count: i32,
        }
    });
    assert!(inv_err.contains("min <= max"), "got: {inv_err}");

    let misplaced_err = expand_model_err(quote! {
        #[norm(trim)]
        struct Email(String);
    });
    assert!(
        misplaced_err.contains("#[norm(...)] is only supported on fields"),
        "got: {misplaced_err}"
    );

    let variant_err = expand_model_err(quote! {
        enum Input {
            #[check(email)]
            Personal { email: String },
        }
    });
    assert!(
        variant_err.contains("#[check(...)] is only supported on fields"),
        "got: {variant_err}"
    );
}

#[test]
fn model_empty_ts_type_rejected() {
    let err = expand_model_err(quote! {
        #[pactum(ts_type = "   ")]
        struct CustomId(String);
    });
    assert!(
        err.contains("ts_type must be a non-empty TypeScript type expression"),
        "got: {err}"
    );
}

#[test]
fn model_async_or_scoped_inside_combinator_rejected() {
    let any_err = expand_model_err(quote! {
        #[pactum(resolver = MyResolver)]
        struct User {
            #[check(any(resolve(check_unique)))]
            name: String,
        }
    });
    assert!(
        any_err.contains("async or scoped checks are not supported inside any"),
        "got: {any_err}"
    );

    let not_err = expand_model_err(quote! {
        #[pactum(resolver = MyResolver)]
        struct User {
            #[check(not(scope(server, non_empty)))]
            name: String,
        }
    });
    assert!(
        not_err.contains("async or scoped checks are not supported inside not"),
        "got: {not_err}"
    );
}

#[test]
fn model_missing_resolver_rejected() {
    let unscoped_err = expand_model_err(quote! {
        struct User {
            #[check(resolve(check_email))]
            email: String,
        }
    });
    assert!(
        unscoped_err.contains("async checks require #[pactum(resolver = MyResolver)]"),
        "got: {unscoped_err}"
    );

    let scoped_err = expand_model_err(quote! {
        #[pactum(scope(server, feature = "server"))]
        struct User {
            #[check(scope(server, resolve(check_email)))]
            email: String,
        }
    });
    assert!(
        scoped_err.contains(
            "async checks in scope `server` require #[pactum(scope(server, resolver = MyResolver))]"
        ),
        "got: {scoped_err}"
    );
}

#[test]
fn model_complex_enum_and_scoped_smoke_expands() {
    let out = expand_model_ok(quote! {
        #[pactum(
            resolver = GlobalResolver,
            scope(server, resolver = ServerResolver, feature = "server"),
            scope(admin, type = AdminScope),
            scope(billing, resolver = BillingResolver)
        )]
        enum AccountInput {
            Personal {
                #[norm(trim, lowercase)]
                #[check(email, resolve(check_unique_email))]
                email: String,
                #[check(scope(server, resolve(check_server_quota)))]
                plan: String,
                ctx: String,
                resolver: String,
            },
            Business(#[check(scope(admin, non_empty), scope(billing, non_empty))] String),
            Guest,
        }
    });
    assert!(out.contains("Server"), "missing Server scope");
    assert!(out.contains("AdminScope"), "missing custom scope type");
    assert!(
        out.contains("AccountInputBillingScope"),
        "missing generated billing scope"
    );
    assert!(out.contains("validate_async"), "missing async validator");
}

#[test]
fn rule_diagnostics_and_smoke() {
    let bad_define = expand_define_rule(
        quote! {
            notrule Foo: String => [check(len(min = 1))];
        },
        "::pactum",
    )
    .expect_err("expected missing `rule` keyword error")
    .to_string();
    assert!(bad_define.contains("expected `rule`"), "got: {bad_define}");

    let mut_async_fn: ItemFn = syn::parse2(quote! {
        async fn bad_rule(val: &mut String, r: &MyResolver) -> bool {
            true
        }
    })
    .unwrap();
    let err_mut = expand_rule_attr(quote! {}, mut_async_fn, "::pactum")
        .expect_err("expected mut ref error in async pactum_rule")
        .to_string();
    assert!(
        err_mut.contains("async #[pactum_rule] must take (&T, &R) rather than &mut T"),
        "got: {err_mut}"
    );

    let missing_resolver_fn: ItemFn = syn::parse2(quote! {
        async fn bad_rule(val: &String) -> bool {
            true
        }
    })
    .unwrap();
    let err_arity = expand_rule_attr(quote! {}, missing_resolver_fn, "::pactum")
        .expect_err("expected missing resolver error")
        .to_string();
    assert!(
        err_arity.contains("async #[pactum_rule] function must take (&T, &R)"),
        "got: {err_arity}"
    );

    let no_arg_fn: ItemFn = syn::parse2(quote! {
        fn bad_sync_rule() -> bool {
            true
        }
    })
    .unwrap();
    let err_no_arg = expand_rule_attr(quote! {}, no_arg_fn, "::pactum")
        .expect_err("expected missing param error")
        .to_string();
    assert!(
        err_no_arg.contains("#[pactum_rule] function must take (&mut T) or (&T)"),
        "got: {err_no_arg}"
    );

    let by_val_fn: ItemFn = syn::parse2(quote! {
        fn bad_by_val_rule(x: i64) -> bool {
            x > 0
        }
    })
    .unwrap();
    let err_by_val = expand_rule_attr(quote! {}, by_val_fn, "::pactum")
        .expect_err("expected by-value param error")
        .to_string();
    assert!(
        err_by_val.contains("#[pactum_rule] first parameter must be a reference"),
        "got: {err_by_val}"
    );

    let bad_attr_fn: ItemFn = syn::parse2(quote! {
        fn ok_rule(x: &str) -> bool {
            !x.is_empty()
        }
    })
    .unwrap();
    let err_bad_attr = expand_rule_attr(quote! { cod = "BAD" }, bad_attr_fn, "::pactum")
        .expect_err("expected unknown pactum_rule attr error")
        .to_string();
    assert!(
        err_bad_attr.contains("#[pactum_rule(...)] only supports"),
        "got: {err_bad_attr}"
    );

    let missing_comma = expand_model_err(quote! {
        #[pactum(scope(server resolver = Foo))]
        struct User {
            name: String,
        }
    });
    assert!(
        missing_comma.contains("expected `,` between scope(...) arguments"),
        "got: {missing_comma}"
    );
}
