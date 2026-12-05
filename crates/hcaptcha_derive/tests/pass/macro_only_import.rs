// SPDX-FileCopyrightText: 2026 jerusdp
//
// SPDX-License-Identifier: MIT OR Apache-2.0

// The derive must not depend on the caller importing the `Hcaptcha` trait.
use hcaptcha_derive::Hcaptcha;

#[derive(Hcaptcha)]
pub struct ContactForm {
    #[captcha]
    #[allow(dead_code)]
    token: String,
}

fn assert_impl<T: ::hcaptcha::Hcaptcha>() {}

fn main() {
    assert_impl::<ContactForm>();
}
