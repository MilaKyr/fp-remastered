use std::env;
use crate::errors::StateError;
use crate::data_models::{EmailStructure, ToAddress};

#[derive(Clone)]
pub struct SMTP {}

impl SMTP {

    async fn send_request(email: EmailStructure) -> Result<(), StateError> {
        let api_token =  env::var("EMAIL_API_KEY")
            .expect("Failed to find EMAIL_API_KEY in .env");
        let url = env::var("EMAIL_SEND_URL")
            .expect("Failed to find EMAIL_SEND_URL in .env");
        let client = reqwest::Client::new();
        client.post(url)
            .header("Authorization", format!("Bearer {api_token}"))
            .json(&email)
            .send()
            .await?;
        Ok(())
    }

    pub async fn welcome_email(email_address: &String, id_token: &String) -> Result<(), StateError> {
        let email_parts: Vec<_> = email_address.split_terminator("@").collect();
        let name = email_parts.get(0).cloned().unwrap_or("🥸").to_string();
        let mut email = EmailStructure::new_welcome(name, id_token.clone());
        email.to.push(ToAddress{email: email_address.clone()});
        Self::send_request(email).await
    }

    pub async fn new_consent_email(email_address: &String, rp_name: &String, name: &String,) -> Result<(), StateError> {
        let mut email = EmailStructure::new_consent(name.clone(), rp_name.clone());
        email.to.push(ToAddress{email: email_address.clone()});
        Self::send_request(email).await
    }

    pub async fn email_change(email_address: &String, name: &String, new_email: &String,) -> Result<(), StateError> {
        let mut email = EmailStructure::new_email_change(name.clone(), new_email.clone());
        email.to.push(ToAddress{email: email_address.clone()});
        Self::send_request(email).await
    }

}