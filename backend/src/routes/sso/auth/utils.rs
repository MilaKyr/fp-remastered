use std::collections::HashMap;
use std::str::FromStr;
use url::Url;
use uuid::Uuid;
use crate::data_models::is_valid_scope;
use crate::data_models::requsts::{PromptType, ResponseType};
use crate::errors::SSOError;
/**
Authorise RP credentials
*/
#[derive(Debug, PartialEq, Eq)]
pub struct AuthClientCredentials {
    pub(crate) id: Uuid,
    pub(crate) redirect_url: Url,
}

/**
Extracts client_id and redirect_uri from query parameters
Tries to convert client_id to UUID, and redirect_uri to URL
*/
pub fn extract_client(auth_query: &HashMap<String, String>) -> Option<AuthClientCredentials> {
    let client_id = auth_query.get(&"client_id".to_string())?;
    let client_uuid = Uuid::from_str(&client_id).ok()?;
    let redirect_uri = auth_query.get(&"redirect_uri".to_string())?;
    let redirect_url = Url::parse(&redirect_uri).ok()?;
    Some(AuthClientCredentials {
        id: client_uuid,
        redirect_url,
    })
}

/**
Computes Shannon entripy
* `s` - string
*/
pub fn shannon_entropy(s: &String) -> f32 {
    // if string is empty, entropy is zero
    let n = s.len() as f32;
    if n == 0.0 {
        return 0.0;
    }
    // calculate how many times each character appears in the string
    let mut hm = HashMap::new();
    for c in s.chars() {
        hm.entry(c).and_modify(|v| *v += 1).or_insert(1);
    }
    // if only one element in the hashmap, entropy is zero
    if hm.len() == 1 {
        return 0.0;
    }
    let mut entropy = 0.0;
    for cnt in hm.values() {
        let prob = *cnt as f32 / n;
        entropy -= prob * prob.log2();
    }
    entropy
}

/**
Maximum Shannon entropy
Calculate if every character was seen only once
*/
pub fn max_shannon_entropy(n: f32) -> f32 {
    let prob = 1.0 / n;
    prob * prob.log2() * n * -1.0
}


/**
Check of entropy of the string is at least higher than 0.5 entropy
*/
pub fn entropy_average_up(value: &String) -> bool {
    let max_entropy = max_shannon_entropy(value.len() as f32);
    let current_entropy = shannon_entropy(value);
    current_entropy >= max_entropy / 2.0
}

/**
Gets the state value from query parameters, and checks if
1) state value is at least 4 characters long
2) state is not static "State" string
3) entropy is at least medium
*/
pub fn get_state(auth_query: &HashMap<String, String>) -> Option<String> {
    let state = auth_query.get(&"state".to_string())?;
    if state.len() < 4 || state.to_ascii_lowercase() == "state".to_string() || !entropy_average_up(state)
    {
        return None;
    }
    Some(state.clone())
}

/**
Gets the state value from query parameters, and checks if
1) state value is at least 4 characters long
2) state is not static "State" string
3) entropy is at least medium
*/
pub fn check_nonce(auth_query: &HashMap<String, String>) -> Option<String> {
    let scopes = auth_query.get(&"scope".to_string())?;
    if scopes.contains("openid") {
        let nonce = auth_query.get(&"nonce".to_string())?;
        if nonce.len() < 4  || nonce.to_ascii_lowercase() == "nonce".to_string() || !entropy_average_up(nonce) {
            return None;
        }
        return Some(nonce.clone())
    }
    Some("nonce not required".to_string())
}

/**
Gets the prompt value, which is a white-space separated list of values
and tries to convert each string to PromptType.
If fails, SSOError returned.
*/
pub fn get_prompts(auth_query: &HashMap<String, String>) -> Result<Vec<PromptType>, SSOError> {
    match auth_query.get("prompt") {
        Some(value) => {
            // check if None is present
            let mut contains_none = false;
            let mut variants = vec![];
            for v in value.split_ascii_whitespace() {
                if let Ok(ok) = PromptType::from_str(v) {
                    variants.push(ok);
                    if ok == PromptType::None {
                        contains_none = true;
                    }
                }
            }
            // check if None is present and seen at least 2 variant,
            // return Invalid request error
            if contains_none && variants.len() > 1 {
                return Err(SSOError::InvalidRequest);
            }
            Ok(variants)
        }
        None => Ok(vec![]),
    }
}

/**
Checks query parameters.
*/
pub fn valid_query_params(auth_query: &HashMap<String, String>) -> Result<(), SSOError> {
    for (key, value) in auth_query.iter() {
        match key.as_str() {
            // check if every value in id_scope is valid scope name
            "id_scope" => {
                if !is_valid_scope(value) {
                    return Err(SSOError::InvalidScope);
                }
            }
            // check if every value in scope is valid scope name
            "scope" => {
                if !is_valid_scope(value) {
                    return Err(SSOError::InvalidScope);
                }
            }
            // check if response type is code
            "response_type" => { let _ = ResponseType::from_str(value)?; },
            // check code challenge method is S256
            "code_challenge_method" => {
                if value != &"S256".to_string() {
                    return Err(SSOError::InvalidRequest);
                }
            }
            // implementation does not support registration parameter
            "registration" => return Err(SSOError::RegistrationNotSupported),
            _ => {}
        }
    }
    // PKCE code challenge should be present
    if let None = auth_query.get("code_challenge") {
        return Err(SSOError::InvalidRequest)
    };
    // Response type should be present
    if let None = auth_query.get("response_type") {
        return Err(SSOError::InvalidRequest)
    };
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_extract_client() {
        let payload  = HashMap::from([
            ("client_id".to_string(), "7b1e370e-8ec5-4d37-9432-ed8831634f84".to_string()),
            ("redirect_uri".to_string(), "https://example.com".to_string())]);
        let client = extract_client(&payload);
        assert!(client.is_some());
        let expected = AuthClientCredentials {
            id: Uuid::from_str("7b1e370e-8ec5-4d37-9432-ed8831634f84").unwrap(),
            redirect_url: Url::from_str("https://example.com").unwrap(),
        };
        assert_eq!(expected, client.unwrap());
    }

    #[test]
    fn test_decode_extract_client_fails_client_id() {
        let payload  = HashMap::from([
            ("client_id".to_string(), "test1".to_string()),
            ("redirect_uri".to_string(), "https://example.com".to_string())]);
        let client = extract_client(&payload);
        assert!(client.is_none());
    }

    #[test]
    fn test_decode_extract_client_fails_urls() {
        let payload  = HashMap::from([
            ("client_id".to_string(), "7b1e370e-8ec5-4d37-9432-ed8831634f84".to_string()),
            ("redirect_uri".to_string(), "example.com".to_string())]);
        let client = extract_client(&payload);
        assert!(client.is_none());
    }

    #[test]
    fn text_shannon_entropy() {
        let entropy = shannon_entropy(&"aaaaaaa".to_string());
        assert!((entropy - 0.0) < f32::EPSILON);
    }

    #[test]
    fn text_shannon_entropy_empty() {
        let entropy = shannon_entropy(&"".to_string());
        assert!((entropy - 0.0) < f32::EPSILON);
    }

    #[test]
    fn text_max_shannon_entropy() {
        let entropy = shannon_entropy(&"1234567".to_string());
        let max_entropy = max_shannon_entropy(7f32);
        assert!((max_entropy - entropy) < f32::EPSILON);
    }

    #[test]
    fn text_shannon_entropy_mid_high_fails() {
        assert!(!entropy_average_up(&"1233333".to_string()));
    }

    #[test]
    fn text_shannon_entropy_mid_high() {
        assert!(entropy_average_up(&"1234567".to_string()));
    }

    #[test]
    fn text_get_state_none() {
        let result = get_state(&HashMap::new());
        assert!(result.is_none());
    }

    #[test]
    fn text_get_state_empty() {
        let payload = HashMap::from([("state".to_string(), "".to_string())]);
        let result = get_state(&payload);
        assert!(result.is_none());
    }

    #[test]
    fn text_get_state_short() {
        let payload = HashMap::from([("state".to_string(), "abc".to_string())]);
        let result = get_state(&payload);
        assert!(result.is_none());
    }

    #[test]
    fn text_get_state_static() {
        let payload = HashMap::from([("state".to_string(), "state".to_string())]);
        let result = get_state(&payload);
        assert!(result.is_none());
    }

    #[test]
    fn text_get_state_works() {
        let payload = HashMap::from([("state".to_string(), "1234567890".to_string())]);
        let result = get_state(&payload);
        assert!(result.is_some());
    }

    #[test]
    fn text_get_state_entropy() {
        let payload = HashMap::from([("state".to_string(), "aaaaaaaab".to_string())]);
        let result = get_state(&payload);
        assert!(result.is_none());
    }

    #[test]
    fn test_check_nonce_works() {
        let payload = HashMap::from([("scope".to_string(), "scooope".to_string())]);
        let nonce = check_nonce(&payload);
        assert!(nonce.is_some());
    }

    #[test]
    fn test_check_nonce_must_be_present() {
        let payload = HashMap::from([("scope".to_string(), "openid".to_string())]);
        let nonce = check_nonce(&payload);
        assert!(nonce.is_none());
    }

    #[test]
    fn test_check_nonce_static() {
        let payload = HashMap::from([("scope".to_string(), "openid".to_string()),
            ("nonce".to_string(), "nonce".to_string())]);
        let nonce = check_nonce(&payload);
        assert!(nonce.is_none());
    }

    #[test]
    fn test_check_nonce_short() {
        let payload = HashMap::from([("scope".to_string(), "openid".to_string()),
            ("nonce".to_string(), "abc".to_string())]);
        let nonce = check_nonce(&payload);
        assert!(nonce.is_none());
    }

    #[test]
    fn test_check_nonce_entropy() {
        let payload = HashMap::from([("scope".to_string(), "openid".to_string()),
            ("nonce".to_string(), "aaaaaaaabc".to_string())]);
        let nonce = check_nonce(&payload);
        assert!(nonce.is_none());
    }

    #[test]
    fn test_get_prompts_empty() {
        let result = get_prompts(&HashMap::new());
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[test]
    fn test_get_prompts_none() {
        let payload = HashMap::from([("prompt".to_string(), "none".to_string())]);
        let result = get_prompts(&payload);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), vec![PromptType::None]);
    }

    #[test]
    fn test_get_prompts_login() {
        let payload = HashMap::from([("prompt".to_string(), "login".to_string())]);
        let result = get_prompts(&payload);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), vec![PromptType::Login]);
    }

    #[test]
    fn test_get_prompts_multiple() {
        let payload = HashMap::from([("prompt".to_string(), "login consent".to_string())]);
        let result = get_prompts(&payload);
        assert!(result.is_ok());
        let unwraped = result.unwrap();
        assert!(unwraped.contains(&PromptType::Login));
        assert!(unwraped.contains(&PromptType::Consent));
    }

    #[test]
    fn test_get_prompts_fails() {
        let payload = HashMap::from([("prompt".to_string(), "login consent none".to_string())]);
        let result = get_prompts(&payload);
        assert!(result.is_err());
    }

    #[test]
    fn test_valid_query_params_fails_idscope(){
        let payload = HashMap::from([
            ("id_scope".to_string(), "unknown".to_string()),
            ("scope".to_string(), "name".to_string()),
            ("response_mode".to_string(), "code".to_string()),
            ("code_challenge_method".to_string(), "S256".to_string()),
            ("code_challenge".to_string(), "code_challenge".to_string()),
            ("response_type".to_string(), "code".to_string()),]);
        let result = valid_query_params(&payload);
        assert!(result.is_err());
        assert_eq!(result.map_err(|err| err.to_string()).err(), Some("invalid_scope".to_string()));
    }

    #[test]
    fn test_valid_query_params_fails_scope(){
        let payload = HashMap::from([
            ("id_scope".to_string(), "name".to_string()),
            ("scope".to_string(), "unknown".to_string()),
            ("response_mode".to_string(), "code".to_string()),
            ("code_challenge_method".to_string(), "S256".to_string()),
            ("code_challenge".to_string(), "code_challenge".to_string()),
            ("response_type".to_string(), "code".to_string()),]);
        let result = valid_query_params(&payload);
        assert!(result.is_err());
        assert_eq!(result.map_err(|err| err.to_string()).err(), Some("invalid_scope".to_string()));
    }

    #[test]
    fn test_valid_query_params_fails_response_type(){
        let payload = HashMap::from([
            ("id_scope".to_string(), "name".to_string()),
            ("scope".to_string(), "name".to_string()),
            ("response_mode".to_string(), "code".to_string()),
            ("code_challenge_method".to_string(), "S256".to_string()),
            ("code_challenge".to_string(), "code_challenge".to_string())]);
        let result = valid_query_params(&payload);
        assert!(result.is_err());
        assert_eq!(result.map_err(|err| err.to_string()).err(), Some("invalid_request".to_string()));
    }
}
