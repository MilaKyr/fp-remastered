use crate::data_models::requsts::ResponseMode;
use actix_web::web::{Redirect};
use std::collections::HashMap;
use std::str::FromStr;
use actix_web::{HttpRequest, HttpResponse, Responder};
use actix_web::body::EitherBody;
use actix_web::http::header;
use actix_web::http::header::{CacheControl, CacheDirective, HeaderValue, PRAGMA};
use url::Url;

/**
Construct URL parameters
* `host` - the URL address
* `params` - URL query parameters
*/
pub fn construct_url(host: &String, params: &[(&str, &str)]) -> String {
    let mut url = Url::parse(&host).expect("Bad host in URL");
    for (p, q) in params {
        url.query_pairs_mut().append_pair(p, &q);
    }
    url.to_string()
}

/**
Converts response parameters as query or fragment in the URL
*/
pub fn get_appropriate_response(
    request: &HttpRequest,
    response_mode: Option<String>,
    uri: &String,
    params: &[(&str, &str)],
) -> HttpResponse<EitherBody<()>> {
    let response_mode_type = response_mode
        .and_then(|v| Some(ResponseMode::from_str(&v).ok()))
        .flatten();
    if let Some(response_mode) = response_mode_type {
        if response_mode == ResponseMode::Fragment {
            let url = construct_url(uri, params);
            let fragment_url = url.replace("?", "#");
            return redirect_to(request, &fragment_url);
        }
    }
    redirect_to(request, &construct_url(uri, params))
}

/**
Checks for duplicated parameters in vector.
Only looks for the first value from tuple
*/
pub fn duplicated_params(values: &Vec<(String, String)>) -> bool {
    let mut cnts = HashMap::new();
    for val in values.iter() {
        match cnts.get(&val.0) {
            Some(_) => return true,
            None => { let _ = cnts.insert(val.0.clone(), 1); },
        }
    }
    false
}

/**
Function that redirect to the destination with custom headers:
1. X-Frame-Option denied
2. No-referer policy
3. Cache is not stored
4. Pragma is not stored
*/
pub fn redirect_to(request: &HttpRequest, url: &String) -> HttpResponse<EitherBody<()>> {
    Redirect::to(format!("{}#_", url.to_string()))
        .see_other()
        .customize()
        .append_header((header::X_FRAME_OPTIONS, HeaderValue::from_static("deny")))
        .append_header((header::REFERRER_POLICY, HeaderValue::from_static("no-referrer")))
        .append_header(CacheControl(vec![CacheDirective::NoStore]))
        .append_header((PRAGMA, HeaderValue::from_static("no_store")))
        .respond_to(request)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_duplicated_params_exists() {
        let exists = duplicated_params(&vec![("a".to_string(), "1".to_string()),
                                         ("a".to_string(), "2".to_string()),
                                         ("b".to_string(), "3".to_string())]);
        assert!(exists)
    }

    #[test]
    fn test_duplicated_params_not_exists() {
        let exists = duplicated_params(&vec![("a".to_string(), "1".to_string()),
                                             ("b".to_string(), "3".to_string())]);
        assert!(!exists)
    }
    
    #[test]
    fn test_construct_url() {
        let url = construct_url(&"http://127.0.0.1/api".to_string(), &[("a", "1"), ("b", "2"), ("c", "3")]);
        assert!(url.starts_with("http://127.0.0.1/api?a=1&b=2&c=3"));
    }

}