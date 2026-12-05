// SPDX-FileCopyrightText: 2026 jerusdp
//
// SPDX-License-Identifier: MIT OR Apache-2.0

// The derive works when only the macro is imported, not the trait.
use hcaptcha_derive::Hcaptcha;

#[derive(Hcaptcha)]
struct Test {
    #[captcha]
    hcaptcha: String,
}

fn assert_impl<T: hcaptcha::Hcaptcha>() {}

fn main() {
    assert_impl::<Test>();
}
