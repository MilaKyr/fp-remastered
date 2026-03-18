use crate::data_models::scope::SsoClaims;
use crate::data_models::AcceptedScope;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, Debug, Default, Clone, PartialEq, Eq, ToSchema)]
pub struct UserInfoResponse {
    sub: String,
    #[serde(flatten)]
    scopes: SsoClaims,
}

impl UserInfoResponse {
    pub fn new(sub: String, scopes: &Vec<AcceptedScope>) -> Self {
        let mut res = UserInfoResponse::default();
        res.sub = sub;
        res.scopes = SsoClaims::new_with_scope(scopes);
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_userinfo_new() {
        let sub = "sub".to_string();
        let expected = UserInfoResponse {
            sub: sub.clone(),
            scopes: SsoClaims::default(),
        };
        let result = UserInfoResponse::new(sub, &vec![]);
        assert_eq!(expected, result);
    }
}