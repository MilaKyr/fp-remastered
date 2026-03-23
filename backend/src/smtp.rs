use reqwest::Client;
use crate::configuration::EmailSettings;
use crate::errors::StateError;
use crate::data_models::{EmailStructure, ToAddress};

/**
Communicates with Mail provider
*/
#[derive(Clone)]
pub struct SMTP {}

impl SMTP {

    /// Send email request to email provider
    async fn send_request(email: EmailStructure, email_config: &EmailSettings) -> Result<(), StateError> {
        let client = Client::new();
        client.post(email_config.send_url.clone())
            .header("Authorization", format!("Bearer {}", email_config.api_key))
            .json(&email)
            .send()
            .await?;
        Ok(())
    }

    /// Send welcome email
    pub async fn welcome_email(email_address: &String, id_token: &String, email_config: &EmailSettings) -> Result<(), StateError> {
        let email_parts: Vec<_> = email_address.split_terminator("@").collect();
        let name = email_parts.get(0).cloned().unwrap_or("🥸").to_string();
        let mut email = EmailStructure::new_welcome(name, id_token.clone(), email_config);
        email.to.push(ToAddress{email: email_address.clone()});
        Self::send_request(email, email_config).await
    }

    /// Send email about new consent
    pub async fn new_consent_email(email_address: &String, rp_name: &String, name: &String, email_config: &EmailSettings) -> Result<(), StateError> {
        let mut email = EmailStructure::new_consent(name.clone(), rp_name.clone(), email_config);
        email.to.push(ToAddress{email: email_address.clone()});
        Self::send_request(email, email_config).await
    }

    /// Inform about email change
    pub async fn email_change(email_address: &String, name: &String, new_email: &String, email_config: &EmailSettings) -> Result<(), StateError> {
        let mut email = EmailStructure::new_email_change(name.clone(), new_email.clone(), email_config);
        email.to.push(ToAddress{email: email_address.clone()});
        Self::send_request(email, email_config).await
    }

    /// Send login code to business account
    pub async fn business_login(email_address: &String, code: &String, email_config: &EmailSettings) -> Result<(), StateError> {
        let mut email = EmailStructure::new_business_login(code, email_config);
        email.to.push(ToAddress{email: email_address.clone()});
        Self::send_request(email, email_config).await
    }

    /// Send welcome email to business account
    pub async fn business_welcome(email_address: &String, name: &String, token: &String, email_config: &EmailSettings) -> Result<(), StateError> {
        let mut email = EmailStructure::business_welcome(name, token, email_config);
        email.to.push(ToAddress{email: email_address.clone()});
        Self::send_request(email, email_config).await
    }
}
