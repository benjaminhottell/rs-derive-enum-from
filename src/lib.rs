//! Provides the [`EnumFrom`] macro.

#[doc = include_str!("../README.md")]
#[cfg(doctest)]
struct ReadmeDoctests;

use zotm::Zotm;
use quote::quote;

/// Provides a macro for quickly generating [`From`] implementations for enums.
///
/// ## Example
///
/// The below example will generate an implementations of `From<i32>` and `From<i64>` for the
/// `Number` enum.
///
/// ```rust
/// use derive_enum_from::EnumFrom;
/// 
/// #[derive(Debug, PartialEq, EnumFrom)]
/// pub enum Number {
///     I32(#[from] i32),
///     I64(#[from] i64),
///     // ...
/// }
/// ```
#[proc_macro_derive(EnumFrom, attributes(from))]
pub fn derive(
    input: proc_macro::TokenStream,
) -> proc_macro::TokenStream {

    let input = syn::parse_macro_input!(input as syn::DeriveInput);

    let the_enum = match input.data {
        syn::Data::Enum(x) => x,
        _ => panic!("EnumFrom can only apply to enums"),
    };

    let enum_ident = input.ident;

    let (impl_gen, impl_ty_gen, impl_where_gen) = input.generics.split_for_impl();

    let mut impls = Vec::new();

    for variant in the_enum.variants {

        let variant_ident = variant.ident;

        match variant.fields {
            syn::Fields::Unnamed(fields) => {

                let field = match Zotm::from_iter(fields.unnamed) {
                    Zotm::Zero => continue,
                    Zotm::TooMany => panic!("#[from] can only apply to one unnamed field"),
                    Zotm::One(x) => x,
                };

                if !field.attrs.iter().any(|x| x.path().is_ident("from")) {
                    continue;
                }

                let field_ty = field.ty;

                impls.push(quote! {
                    impl #impl_gen ::core::convert::From<#field_ty>
                        for #enum_ident #impl_ty_gen
                        #impl_where_gen
                    {
                        fn from(value: #field_ty) -> Self {
                            #enum_ident::#variant_ident(value)
                        }
                    }
                });

            }
            syn::Fields::Named(fields) => {

                let field = match Zotm::from_iter(fields.named) {
                    Zotm::Zero => continue,
                    Zotm::TooMany => panic!("#[from] can only apply to one named field"),
                    Zotm::One(x) => x,
                };

                if !field.attrs.iter().any(|x| x.path().is_ident("from")) {
                    continue;
                }

                let field_ty = field.ty;
                let field_ident = field.ident;

                impls.push(quote! {
                    impl #impl_gen ::core::convert::From<#field_ty>
                        for #enum_ident #impl_ty_gen
                        #impl_where_gen
                    {
                        fn from(value: #field_ty) -> Self {
                            #enum_ident::#variant_ident {
                                #field_ident: value,
                            }
                        }
                    }
                });

            }
            syn::Fields::Unit => {
                continue;
            }
        };

    }

    quote! {
        #( #impls )*
    }.into()
}
