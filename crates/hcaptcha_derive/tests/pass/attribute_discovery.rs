// SPDX-FileCopyrightText: 2026 jerusdp
//
// SPDX-License-Identifier: MIT OR Apache-2.0

// Hcaptcha helper attributes must be discovered regardless of their position
// among a field's other attributes. Unrelated attributes, including ones with
// multi-segment paths, must be ignored.
use hcaptcha_derive::Hcaptcha;

#[derive(Hcaptcha)]
pub struct ContactForm {
    #[doc = "The hCaptcha response token."]
    #[captcha]
    token: String,
    #[rustfmt::skip]
    #[remoteip]
    remote_ip: String,
    #[allow(dead_code)]
    #[sitekey]
    sitekey: String,
}

fn assert_impl<T: ::hcaptcha::Hcaptcha>() {}

fn main() {
    assert_impl::<ContactForm>();
}
