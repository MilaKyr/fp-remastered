use crate::data_models::{AcceptedScope, ScopeType};
use std::collections::HashSet;
use std::str::FromStr;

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

pub fn is_validate_scope(scope: &String) -> bool {
    for sc in scope.split_ascii_whitespace() {
        if let Err(_) = ScopeType::from_str(sc) {
            return false;
        }
    }
    true
}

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
