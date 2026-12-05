// SPDX-FileCopyrightText: 2026 jerusdp
//
// SPDX-License-Identifier: MIT OR Apache-2.0

// The derive must not depend on any name the caller can redefine: the
// prelude types and variants, `std` and the `hcaptcha` crate itself.
#![allow(dead_code, non_snake_case, non_camel_case_types)]

use hcaptcha_derive::Hcaptcha;

type Result<T> = ::core::result::Result<T, ()>;
struct Box;
struct Option;
struct String;
struct Ok;
struct Err;
struct Some;
mod std {}
mod core {}
mod hcaptcha {}

#[derive(Hcaptcha)]
pub struct ContactForm {
    #[captcha]
    token: ::std::string::String,
    #[remoteip]
    ip: ::std::string::String,
    #[sitekey]
    key: ::std::string::String,
}

fn assert_impl<T: ::hcaptcha::Hcaptcha>() {}

fn main() {
    assert_impl::<ContactForm>();
}
