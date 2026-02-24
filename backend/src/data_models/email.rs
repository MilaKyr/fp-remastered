use std::env;
use serde::{Deserialize, Serialize};

pub enum EmailType {
    Welcome,
    EmailChange,
    NewConsent
}


impl EmailType {
    pub fn template_id(&self) -> String {
        match self {
            EmailType::Welcome =>  env::var("EMAIL_WELCOME_TEMPLATE_UUID").expect("Failed to find EMAIL_TEMPLATE_UUID in .env"),
            EmailType::EmailChange => env::var("EMAIL_CHANGE_TEMPLATE_UUID").expect("Failed to find EMAIL_CHANGE_TEMPLATE_UUID in .env"),
            EmailType::NewConsent => env::var("EMAIL_CONSENT_TEMPLATE_UUID").expect("Failed to find EMAIL_CONSENT_TEMPLATE_UUID in .env"),
        }
    }
}


#[derive(Clone, Serialize, Deserialize)]
pub struct FromAddress {
    pub email: String,
    pub name: String,
}

impl Default for FromAddress {
    fn default() -> Self {
        let from_email = env::var("EMAIL_FROM_EMAIL")
            .expect("Failed to find EMAIL_FROM_EMAIL in .env");
        let from_name = env::var("EMAIL_FROM_NAME")
            .expect("Failed to find EMAIL_FROM_NAME in .env");
        Self {
            email: from_email,
            name: from_name,
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct ToAddress {
    pub email: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct TemplateVariables {
    pub company_info_name: String,
    pub company_info_address: String,
    pub company_info_city: String,
    pub company_info_country: String,
    pub company_info_zip_code: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rp_name: Option<String>,
}

impl TemplateVariables {
    pub fn new_with_name(name: String) -> Self {
        let company_name = env::var("EMAIL_COMPANY_NAME")
            .expect("Failed to find EMAIL_COMPANY_NAME in .env");
        Self {
            company_info_name: company_name,
            company_info_address: "Pilsudzkiego 13D".to_string(),
            company_info_city: "Warsaw".to_string(),
            company_info_country: "Poland".to_string(),
            company_info_zip_code: "03-0000".to_string(),
            name,
            token: None,
            email: None,
            rp_name: None,
        }
    }
}


#[derive(Clone, Serialize, Deserialize)]
pub struct EmailStructure {
    pub from: FromAddress,
    pub to: Vec<ToAddress>,
    pub template_uuid: String,
    pub template_variables: TemplateVariables
}

impl EmailStructure {

    pub fn new_welcome(name: String, token: String) -> EmailStructure {
        let mut template_variables = TemplateVariables::new_with_name(name);
        template_variables.token = Some(token);
        Self {
            from: FromAddress::default(),
            to: vec![],
            template_uuid: EmailType::Welcome.template_id(),
            template_variables,

        }
    }

    pub fn new_email_change(name: String, email: String) -> EmailStructure {
        let mut template_variables = TemplateVariables::new_with_name(name);
        template_variables.email = Some(email);
        Self {
            from: FromAddress::default(),
            to: vec![],
            template_uuid: EmailType::EmailChange.template_id(),
            template_variables
        }
    }

    pub fn new_consent(name: String, rp_name: String) -> EmailStructure {
        let mut template_variables = TemplateVariables::new_with_name(name);
        template_variables.rp_name = Some(rp_name);
        Self {
            from: FromAddress::default(),
            to: vec![],
            template_uuid: EmailType::NewConsent.template_id(),
            template_variables
        }
    }
}

