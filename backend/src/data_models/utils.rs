use crate::data_models::{AcceptedScope, ScopeType};
use std::collections::HashSet;
use std::str::FromStr;

/**
Transforms scope names as white-space separated string to hashset of ScopeType
* `scope` - white-space separated list of scope names
*/
pub fn transform_scopes(scope: &Option<String>) -> HashSet<ScopeType> {
    let mut out = HashSet::new();
    if let Some(req_scope) = scope {
        for sc in req_scope.split_ascii_whitespace() {
            if let Ok(scope_name) = ScopeType::from_str(sc) {
                out.insert(scope_name);
            }
        }
    }
    out
}

/**
Looks if all the values in white-space separated string are known
* `scope` - white-space separated list of scope names
*/
pub fn is_valid_scope(scope: &String) -> bool {
    for sc in scope.split_ascii_whitespace() {
        if let Err(_) = ScopeType::from_str(sc) {
            return false;
        }
    }
    true
}

/**
Combines scopes from `scope` and `id_scope` parameters
*/
pub fn unify_scopes(
    oauth_scopes: Vec<AcceptedScope>,
    oidc_scopes: Vec<AcceptedScope>,
) -> Vec<String> {
    let mut all = HashSet::new();
    for oauth_scope in oauth_scopes.into_iter() {
        all.insert(oauth_scope.scope_type.to_string());
    }
    for oidc_scope in oidc_scopes.into_iter() {
        all.insert(oidc_scope.scope_type.to_string());
    }
    all.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use crate::data_models::ClaimName;
    use super::*;

    #[test]
    fn test_unify_scopes() {
        let oauth_scopes = vec![
            AcceptedScope {
                scope_type_id: 0,
                scope_type: ScopeType::OpenId,
                value: "open_id".to_string(),
                original_value: "open_id".to_string(),
            }
        ];
        let oidc_scopes = vec![
             AcceptedScope {
                scope_type_id: 0,
                scope_type: ScopeType::OpenId,
                value: "open_id".to_string(),
                original_value: "open_id".to_string(),
            },
            AcceptedScope {
                scope_type_id: 1,
                scope_type: ScopeType::Profile(ClaimName::Name),
                value: "name".to_string(),
                original_value: "name".to_string(),
            }
        ];
        let result = unify_scopes(oauth_scopes, oidc_scopes);
        assert!(result.contains(&"name".to_string()));
        assert!(result.contains(&"openid".to_string()));
    }

    #[test]
    fn test_is_valid_scope() {
        let scopes = "openid name surname".to_string();
        assert!(is_valid_scope(&scopes));
    }

    #[test]
    fn test_is_valid_scope_fails() {
        let scopes = "openid name unk surname".to_string();
        assert!(!is_valid_scope(&scopes));
    }

    #[test]
    fn test_transform_scopes() {
        let scopes = "openid name unk surname".to_string();
        let result = transform_scopes(&Some(scopes));
        let expected: HashSet<ScopeType> = vec![ScopeType::OpenId,
                                                ScopeType::Profile(ClaimName::Surname),
                                                ScopeType::Profile(ClaimName::Name)].into_iter().collect();
        assert_eq!(result, expected);
    }
}