use std::env;
use serde::{Deserialize, Serialize};
use crate::errors::StateError;

#[derive(Clone)]
pub struct SMTP {}

#[derive(Clone, Serialize, Deserialize)]
pub struct FromAddress {
    email: String,
    name: String,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct ToAddress {
    email: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct WelcomeVariables {
    name: String,
    token: String,
    company_info_name: String,
    company_info_address: String,
    company_info_city: String,
    company_info_country: String,
    company_info_zip_code: String
}

#[derive(Clone, Serialize, Deserialize)]
struct Email {
    from: FromAddress,
    to: Vec<ToAddress>,
    template_uuid: String,
    template_variables: WelcomeVariables
}

impl Default for Email {
    fn default() -> Email {
        let from_email = env::var("EMAIL_FROM_EMAIL")
            .expect("Failed to find EMAIL_FROM_EMAIL in .env");
        let company_name = env::var("EMAIL_COMPANY_NAME")
            .expect("Failed to find EMAIL_COMPANY_NAME in .env");
        let from_name = env::var("EMAIL_FROM_NAME")
            .expect("Failed to find EMAIL_FROM_NAME in .env");
        let template_uuid = env::var("EMAIL_TEMPLATE_UUID")
            .expect("Failed to find EMAIL_TEMPLATE_UUID in .env");
        Self {
            from: FromAddress {
                email: from_email,
                name: from_name,
            },
            to: vec![],
            template_uuid,
            template_variables: WelcomeVariables {
                name: "".to_string(),
                token: "".to_string(),
                company_info_name: company_name,
                company_info_address: "Pilsudzkiego 13D".to_string(),
                company_info_city: "Warsaw".to_string(),
                company_info_country: "Poland".to_string(),
                company_info_zip_code: "03-0000".to_string(),
            },
        }
    }
}

impl SMTP {

    pub async fn send(email_address: &String, id_token: &String) -> Result<(), StateError> {
        let email = Self::email(email_address, id_token);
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

    fn email(email_address: &String, id_token: &String) -> Email {
        let mut email = Email::default();
        let name: Vec<_> = email_address.split_terminator("@").collect();
        email.template_variables.name = name.get(0).cloned().unwrap_or("🥸").to_string();
        email.template_variables.token = id_token.clone();
        email.to.push(ToAddress{email: email_address.clone()});
        email
    }
}