use hcaptcha_derive::Hcaptcha;
pub struct ContactForm {
    name: String,
    #[allow(dead_code)]
    phone: String,
    email: String,
    #[allow(dead_code)]
    message: String,
    #[captcha]
    token: String,
}
#[automatically_derived]
impl ::core::fmt::Debug for ContactForm {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field5_finish(
            f,
            "ContactForm",
            "name",
            &self.name,
            "phone",
            &self.phone,
            "email",
            &self.email,
            "message",
            &self.message,
            "token",
            &&self.token,
        )
    }
}
impl ::hcaptcha::Hcaptcha for ContactForm {
    fn valid_response(
        &self,
        secret: &str,
        uri: ::core::option::Option<::std::string::String>,
    ) -> ::std::pin::Pin<
        ::std::boxed::Box<
            dyn ::std::future::Future<
                Output = ::core::result::Result<::hcaptcha::Response, ::hcaptcha::Error>,
            >,
        >,
    > {
        let mut client = ::hcaptcha::Client::new();
        if let ::core::option::Option::Some(u) = uri {
            match client.set_url(&u) {
                ::core::result::Result::Ok(c) => client = c,
                ::core::result::Result::Err(e) => {
                    return ::std::boxed::Box::pin(async {
                        ::core::result::Result::Err(e)
                    });
                }
            };
        }
        #[allow(unused_mut)]
        let mut captcha;
        match ::hcaptcha::Captcha::new(&self.token) {
            ::core::result::Result::Ok(c) => captcha = c,
            ::core::result::Result::Err(e) => {
                return ::std::boxed::Box::pin(async { ::core::result::Result::Err(e) });
            }
        };
        let request;
        match ::hcaptcha::Request::new(&secret, captcha) {
            ::core::result::Result::Ok(r) => request = r,
            ::core::result::Result::Err(e) => {
                return ::std::boxed::Box::pin(async { ::core::result::Result::Err(e) });
            }
        };
        ::std::boxed::Box::pin(client.verify(request))
    }
}
