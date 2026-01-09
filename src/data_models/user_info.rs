use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use crate::data_models::AcceptedScope;
use crate::data_models::scope::SsoClaims;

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