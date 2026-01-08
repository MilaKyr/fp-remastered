use std::collections::HashSet;
use crate::data_models::scope::ScopeType;

pub trait ScopeRequest {
    fn scope(&self) -> HashSet<ScopeType>;
}
