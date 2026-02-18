use crate::data_models::scope::SsoClaims;
use crate::data_models::AcceptedScope;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, Debug, ToSchema, Default, Clone)]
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
