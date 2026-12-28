#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs)]
#![cfg_attr(docsrs, feature(rustdoc_missing_doc_code_examples))]
#![cfg_attr(docsrs, warn(rustdoc::invalid_codeblock_attributes))]
// SPDX-FileCopyrightText: 2022 jerusdp
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Derive macro for hcaptcha::Hcaptcha
//!
//! Derives the Hcaptcha trait requirements for a struct such as in the example
//! below of a contact form providing the hcaptcha response token, the
//! client ip address of the client and the Hcaptcha service sitekey.
//!
//! ```rust
//! use hcaptcha::Hcaptcha;
//!
//! #[derive(Hcaptcha)]
//! pub struct ContactForm {
//!     name: String,
//!     phone: String,
//!     email: String,
//!     message: String,
//!     #[captcha]
//!     hcaptcha: String,
//!     #[remoteip]
//!     ip: String,
//!     #[sitekey]
//!     key: String,
//! }
//!```
//!
//! The derive macro provides code such as the following:
//!
//!```rust
//! # use hcaptcha::Hcaptcha;
//! #
//! # pub struct ContactForm {
//! #     name: String,
//! #     phone: String,
//! #     email: String,
//! #     message: String,
//! #     hcaptcha: String,
//! #     ip: String,
//! #     key: String,
//! # }
//! impl ::hcaptcha::Hcaptcha for ContactForm {
//!     fn valid_response(
//!         &self,
//!         secret: &str,
//!         uri: ::core::option::Option<::std::string::String>,
//!     ) -> ::std::pin::Pin<
//!         ::std::boxed::Box<
//!             dyn ::std::future::Future<
//!                 Output = ::core::result::Result<::hcaptcha::Response, ::hcaptcha::Error>,
//!             >,
//!         >,
//!     > {
//!         let mut client = ::hcaptcha::Client::new();
//!         if let ::core::option::Option::Some(u) = uri {
//!             match client.set_url(&u) {
//!                 ::core::result::Result::Ok(c) => client = c,
//!                 ::core::result::Result::Err(e) => {
//!                     return ::std::boxed::Box::pin(async { ::core::result::Result::Err(e) });
//!                 }
//!             };
//!         };
//!         #[allow(unused_mut)]
//!         let mut captcha;
//!         match ::hcaptcha::Captcha::new(&self.hcaptcha) {
//!             ::core::result::Result::Ok(c) => captcha = c,
//!             ::core::result::Result::Err(e) => {
//!                 return ::std::boxed::Box::pin(async { ::core::result::Result::Err(e) });
//!             }
//!         };
//!         match captcha.set_remoteip(&self.ip) {
//!             ::core::result::Result::Ok(c) => captcha = c,
//!             ::core::result::Result::Err(e) => {
//!                 return ::std::boxed::Box::pin(async { ::core::result::Result::Err(e) });
//!             }
//!         };
//!         match captcha.set_sitekey(&self.key) {
//!             ::core::result::Result::Ok(c) => captcha = c,
//!             ::core::result::Result::Err(e) => {
//!                 return ::std::boxed::Box::pin(async { ::core::result::Result::Err(e) });
//!             }
//!         };
//!         let request;
//!         match ::hcaptcha::Request::new(&secret, captcha) {
//!             ::core::result::Result::Ok(r) => request = r,
//!             ::core::result::Result::Err(e) => {
//!                 return ::std::boxed::Box::pin(async { ::core::result::Result::Err(e) });
//!             }
//!         };
//!         ::std::boxed::Box::pin(client.verify(request))
//!     }
//! }
//!```

extern crate proc_macro;

use std::collections::HashMap;

use proc_macro::TokenStream;
use proc_macro2::Ident;
use quote::quote;
use syn::{Data, DataStruct, DeriveInput};

// Keep in sync with the helper attributes registered on `hcaptcha_derive`.
const HELPER_ATTRIBUTES: [&str; 3] = ["captcha", "remoteip", "sitekey"];

/// Derive the Hcaptcha trait for a struct.
///
/// # Example
///
/// ```rust
/// use hcaptcha::Hcaptcha;
///
/// #[derive(Hcaptcha)]
/// pub struct ContactForm {
///     name: String,
///     email: String,
///     phone: String,
///     message: String,
///     #[captcha]
///     token: String,
/// }
/// ```
#[proc_macro_derive(Hcaptcha, attributes(captcha, remoteip, sitekey))]
pub fn hcaptcha_derive(input: TokenStream) -> TokenStream {
    // Construct a representation of Rust code as a syntax tree
    // that we can manipulate
    let ast = syn::parse(input).unwrap();

    // Build the trait implementation, emitting any error as a compile_error!.
    impl_hcaptcha(&ast).unwrap_or_else(|e| e.to_compile_error().into())
}

fn impl_hcaptcha(ast: &DeriveInput) -> Result<TokenStream, syn::Error> {
    let name = &ast.ident;
    let generics = &ast.generics;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let data = &ast.data;

    let data_struct = get_struct_data(data, name)?;

    let attributes = get_attributes(data_struct);

    let captcha = get_required_attribute(&attributes, "captcha", name)?;

    let remoteip = get_optional_attribute(&attributes, "remoteip", "set_remoteip");
    let sitekey = get_optional_attribute(&attributes, "sitekey", "set_sitekey");

    let gen = quote! {
        impl #impl_generics ::hcaptcha::Hcaptcha for #name #ty_generics #where_clause {
            fn valid_response(&self, secret: &str, uri: ::core::option::Option<::std::string::String>) -> ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = ::core::result::Result<::hcaptcha::Response, ::hcaptcha::Error>> >>  {
                let mut client = ::hcaptcha::Client::new();
                if let ::core::option::Option::Some(u) = uri {
                        match client.set_url(&u)
                         {
                            ::core::result::Result::Ok(c) => client = c,
                            ::core::result::Result::Err(e) => {
                                return ::std::boxed::Box::pin(async { ::core::result::Result::Err(e) });
                            }
                        };
                };

                #captcha
                #remoteip
                #sitekey;
                let request;
                match ::hcaptcha::Request::new(&secret, captcha) {
                    ::core::result::Result::Ok(r) => request = r,
                    ::core::result::Result::Err(e) => {
                        return ::std::boxed::Box::pin(async { ::core::result::Result::Err(e) } );
                    }
                };
                ::std::boxed::Box::pin(client.verify(request))
            }
        }
    };
    Ok(gen.into())
}

/// Generate tokens for optional attribute
///
/// # inputs
/// - attributes:   Hashmap of attributes
/// - name:         Name of the attribute to process
/// - method:       Name of the method to insert
///
/// # Output
///
/// Token stream for the method if the named attributed is found
/// Empty token stream of the attribute is not found
///
fn get_optional_attribute(
    attributes: &HashMap<String, &proc_macro2::Ident>,
    name: &str,
    method: &str,
) -> proc_macro2::TokenStream {
    let method = quote::format_ident!("{}", method);
    match attributes.get(name) {
        Some(i) => {
            #[allow(clippy::clone_on_copy)]
            let i = <&proc_macro2::Ident>::clone(i);
            quote! {
                match captcha.#method(&self.#i) {
                    ::core::result::Result::Ok(c) => captcha = c,
                    ::core::result::Result::Err(e) => {
                        return ::std::boxed::Box::pin(async { ::core::result::Result::Err(e) });
                    }
                };
            }
        }
        None => quote! {},
    }
}

/// Generate tokens for required attribute
///
/// # inputs
/// - attributes:   Hashmap of attributes
/// - name:         Name of the attribute to process
///
/// # Output
///
/// Token stream for the method if the named attributed is found
/// Generate compiler error if not found
///
fn get_required_attribute(
    attributes: &HashMap<String, &proc_macro2::Ident>,
    name: &str,
    id: &proc_macro2::Ident,
) -> Result<proc_macro2::TokenStream, syn::Error> {
    match attributes.get(name) {
        Some(i) => {
            #[allow(clippy::clone_on_copy)]
            let i = <&proc_macro2::Ident>::clone(i);
            Ok(quote! {
                #[allow(unused_mut)]
                let mut captcha;
                match ::hcaptcha::Captcha::new(&self.#i) {
                    ::core::result::Result::Ok(c) => captcha = c,
                    ::core::result::Result::Err(e) => {
                        return ::std::boxed::Box::pin(async{ ::core::result::Result::Err(e) });
                    }
                };
            })
        }
        None => {
            let example = r#"
        #[derive(Hcaptcha)]
        struct MyStruct {
            #[captcha]
            hcaptcha: String,
        }"#;
            Err(syn::Error::new_spanned(
                id,
                format!(
                    "Field containing hcaptcha not identified\n\n\
                     help: The field containing the hcaptcha response string must be identified with #[captcha]\n\
                     {example}"
                ),
            ))
        }
    }
}

/// Extract the tokens for the Struct from the data
/// If the data is not stored in the Struct variant abort compilation
/// with an error.
fn get_struct_data<'a>(data: &'a Data, name: &Ident) -> Result<&'a DataStruct, syn::Error> {
    match data {
        Data::Struct(s) => Ok(s),
        _ => {
            let example = r#"
        #[derive(Hcaptcha)]
        struct MyStruct {
            #[captcha]
            hcaptcha: String,
        }"#;
            Err(syn::Error::new_spanned(
                name,
                format!(
                    "Must derive on a struct\n\n\
                     help: This macro can only be implemented on a struct.\n\
                     {example}"
                ),
            ))
        }
    }
}

/// Iterate through every attribute on the struct's fields to find the helper
/// attributes that identify fields relevant to hcaptcha processing. Unrelated
/// attributes, including those with multi-segment paths, are ignored.
fn get_attributes(data_struct: &DataStruct) -> HashMap<String, &Ident> {
    let mut attributes = HashMap::new();

    for field in &data_struct.fields {
        let Some(field_ident) = &field.ident else {
            continue;
        };

        for attr in &field.attrs {
            let Some(attr_ident) = attr.path().get_ident() else {
                continue;
            };
            let attr_name = attr_ident.to_string();
            if HELPER_ATTRIBUTES.contains(&attr_name.as_str()) {
                attributes.insert(attr_name, field_ident);
            }
        }
    }

    attributes
}

#[cfg(test)]
mod tests {
    use proc_macro2::Span;
    use quote::format_ident;
    use std::iter::FromIterator;
    use syn::parse::Parser;
    use syn::{Attribute, DeriveInput, Field, Fields, FieldsNamed};

    use super::*;

    #[test]
    fn test_get_optional_attribute_with_valid_attribute() {
        let mut attributes = HashMap::new();
        let ident = Ident::new("test_field", Span::call_site());
        attributes.insert("test".to_string(), &ident);

        let result = get_optional_attribute(&attributes, "test", "test_method");

        let expected = quote! {
            match captcha.test_method(&self.test_field) {
                ::core::result::Result::Ok(c) => captcha = c,
                ::core::result::Result::Err(e) => {
                    return ::std::boxed::Box::pin(async { ::core::result::Result::Err(e) });
                }
            };
        };

        assert_eq!(result.to_string(), expected.to_string());
    }

    #[test]
    fn test_get_optional_attribute_with_missing_attribute() {
        let attributes = HashMap::new();

        let result = get_optional_attribute(&attributes, "test", "test_method");

        assert_eq!(result.to_string(), quote! {}.to_string());
    }

    #[test]
    fn test_get_optional_attribute_with_different_method_name() {
        let mut attributes = HashMap::new();
        let ident = Ident::new("field", Span::call_site());
        attributes.insert("attr".to_string(), &ident);

        let result = get_optional_attribute(&attributes, "attr", "custom_method");

        let expected = quote! {
            match captcha.custom_method(&self.field) {
                ::core::result::Result::Ok(c) => captcha = c,
                ::core::result::Result::Err(e) => {
                    return ::std::boxed::Box::pin(async { ::core::result::Result::Err(e) });
                }
            };
        };

        assert_eq!(result.to_string(), expected.to_string());
    }

    #[test]
    fn test_get_required_attribute_with_valid_field() {
        let mut attributes = HashMap::new();
        let field_ident = Ident::new("hcaptcha_field", Span::call_site());
        let struct_ident = Ident::new("TestStruct", Span::call_site());

        attributes.insert("captcha".to_string(), &field_ident);

        let result = get_required_attribute(&attributes, "captcha", &struct_ident);
        assert!(!result.unwrap().is_empty());
    }

    #[test]
    fn test_get_required_attribute_wrong_field_name() {
        let mut attributes = HashMap::new();
        let field_ident = Ident::new("hcaptcha_field", Span::call_site());
        let struct_ident = Ident::new("TestStruct", Span::call_site());

        attributes.insert("wrong_name".to_string(), &field_ident);

        // Missing #[captcha] field now yields a recoverable syn::Error
        // (emitted as a compile_error!) instead of aborting/panicking.
        let result = get_required_attribute(&attributes, "captcha", &struct_ident);
        let err = result.expect_err("should error when captcha field is not found");
        assert!(err
            .to_string()
            .contains("Field containing hcaptcha not identified"));
    }

    #[test]
    fn test_get_required_attribute_multiple_fields() {
        let mut attributes = HashMap::new();
        let captcha_field = Ident::new("hcaptcha_field", Span::call_site());
        let other_field = Ident::new("other_field", Span::call_site());
        let struct_ident = Ident::new("TestStruct", Span::call_site());

        attributes.insert("captcha".to_string(), &captcha_field);
        attributes.insert("other".to_string(), &other_field);

        let result = get_required_attribute(&attributes, "captcha", &struct_ident);
        assert!(!result.unwrap().is_empty());
    }

    #[test]
    fn test_get_struct_data_valid_struct() {
        let name = Ident::new("TestStruct", Span::call_site());
        let fields = Fields::Named(FieldsNamed {
            brace_token: Default::default(),
            named: Default::default(),
        });
        let data_struct = DataStruct {
            struct_token: Default::default(),
            fields,
            semi_token: None,
        };
        let data = Data::Struct(data_struct.clone());

        let result = get_struct_data(&data, &name);
        assert_eq!(result.unwrap(), &data_struct);
    }

    #[test]
    fn test_get_attributes_empty_struct() {
        let data_struct = DataStruct {
            fields: Fields::Named(FieldsNamed {
                named: Default::default(),
                brace_token: Default::default(),
            }),
            struct_token: Default::default(),
            semi_token: None,
        };

        let attributes = get_attributes(&data_struct);
        assert!(attributes.is_empty());
    }

    #[test]
    fn test_get_attributes_with_single_field() {
        let ident = format_ident!("field_name");
        let attr = Attribute::parse_outer.parse_str("#[captcha]").unwrap();

        let field = Field {
            attrs: vec![attr[0].clone()],
            vis: syn::Visibility::Inherited,
            ident: Some(ident.clone()),
            colon_token: None,
            ty: syn::Type::Verbatim(proc_macro2::TokenStream::new()),
            modifiers: syn::FieldModifiers::default(),
            default: None,
        };

        let data_struct = DataStruct {
            fields: Fields::Named(FieldsNamed {
                named: syn::punctuated::Punctuated::from_iter(vec![field]),
                brace_token: Default::default(),
            }),
            struct_token: Default::default(),
            semi_token: None,
        };

        let attributes = get_attributes(&data_struct);
        assert_eq!(attributes.len(), 1);
        assert_eq!(attributes.get("captcha").unwrap().to_string(), "field_name");
    }

    #[test]
    fn test_get_attributes_multiple_fields() {
        let field1 = Field {
            attrs: vec![Attribute::parse_outer.parse_str("#[captcha]").unwrap()[0].clone()],
            vis: syn::Visibility::Inherited,
            ident: Some(format_ident!("field1")),
            colon_token: None,
            ty: syn::Type::Verbatim(proc_macro2::TokenStream::new()),
            modifiers: syn::FieldModifiers::default(),
            default: None,
        };

        let field2 = Field {
            attrs: vec![Attribute::parse_outer.parse_str("#[remoteip]").unwrap()[0].clone()],
            vis: syn::Visibility::Inherited,
            ident: Some(format_ident!("field2")),
            colon_token: None,
            ty: syn::Type::Verbatim(proc_macro2::TokenStream::new()),
            modifiers: syn::FieldModifiers::default(),
            default: None,
        };

        let data_struct = DataStruct {
            fields: Fields::Named(FieldsNamed {
                named: syn::punctuated::Punctuated::from_iter(vec![field1, field2]),
                brace_token: Default::default(),
            }),
            struct_token: Default::default(),
            semi_token: None,
        };

        let attributes = get_attributes(&data_struct);
        assert_eq!(attributes.len(), 2);
        assert_eq!(attributes.get("captcha").unwrap().to_string(), "field1");
        assert_eq!(attributes.get("remoteip").unwrap().to_string(), "field2");
    }

    #[test]
    fn test_get_attributes_no_attributes() {
        let field = Field {
            attrs: vec![],
            vis: syn::Visibility::Inherited,
            ident: Some(format_ident!("field1")),
            colon_token: None,
            ty: syn::Type::Verbatim(proc_macro2::TokenStream::new()),
            modifiers: syn::FieldModifiers::default(),
            default: None,
        };

        let data_struct = DataStruct {
            fields: Fields::Named(FieldsNamed {
                named: syn::punctuated::Punctuated::from_iter(vec![field]),
                brace_token: Default::default(),
            }),
            struct_token: Default::default(),
            semi_token: None,
        };

        let attributes = get_attributes(&data_struct);
        assert!(attributes.is_empty());
    }

    #[test]
    fn test_get_attributes_finds_hcaptcha_attributes_after_other_attributes() {
        let input: DeriveInput = syn::parse_quote! {
            struct ContactForm {
                #[doc = "The hCaptcha response token."]
                #[captcha]
                token: String,
                #[allow(dead_code)]
                #[remoteip]
                remote_ip: String,
            }
        };
        let data_struct = get_struct_data(&input.data, &input.ident).unwrap();

        let attributes = get_attributes(data_struct);

        assert_eq!(attributes.len(), 2);
        assert_eq!(attributes["captcha"].to_string(), "token");
        assert_eq!(attributes["remoteip"].to_string(), "remote_ip");
    }

    #[test]
    fn test_get_attributes_skips_multi_segment_attribute_paths() {
        let input: DeriveInput = syn::parse_quote! {
            struct ContactForm {
                #[rustfmt::skip]
                #[captcha]
                token: String,
            }
        };
        let data_struct = get_struct_data(&input.data, &input.ident).unwrap();

        let attributes = get_attributes(data_struct);

        assert_eq!(attributes.len(), 1);
        assert_eq!(attributes["captcha"].to_string(), "token");
    }

    #[test]
    fn test_get_attributes_ignores_unrelated_attributes() {
        let input: DeriveInput = syn::parse_quote! {
            struct ContactForm {
                #[serde]
                token: String,
                #[captcha]
                response: String,
            }
        };
        let data_struct = get_struct_data(&input.data, &input.ident).unwrap();

        let attributes = get_attributes(data_struct);

        assert_eq!(attributes.len(), 1);
        assert_eq!(attributes["captcha"].to_string(), "response");
    }
}
