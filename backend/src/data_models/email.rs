use std::env;
use serde::{Deserialize, Serialize};

pub enum EmailType {
    Welcome,
    EmailChange,
    NewConsent,
    BusinessLogin,
    BusinessWelcome
}


impl EmailType {
    pub fn template_id(&self) -> String {
        match self {
            EmailType::Welcome =>  env::var("EMAIL_WELCOME_TEMPLATE_UUID").expect("Failed to find EMAIL_WELCOME_TEMPLATE_UUID in .env"),
            EmailType::BusinessWelcome =>  env::var("EMAIL_BUSINESS_WELCOME_TEMPLATE_UUID").expect("Failed to find EMAIL_BUSINESS_WELCOME_TEMPLATE_UUID in .env"),
            EmailType::EmailChange => env::var("EMAIL_CHANGE_TEMPLATE_UUID").expect("Failed to find EMAIL_CHANGE_TEMPLATE_UUID in .env"),
            EmailType::NewConsent => env::var("EMAIL_CONSENT_TEMPLATE_UUID").expect("Failed to find EMAIL_CONSENT_TEMPLATE_UUID in .env"),
            EmailType::BusinessLogin => env::var("EMAIL_BUSINESS_TEMPLATE_UUID").expect("Failed to find EMAIL_BUSINESS_TEMPLATE_UUID in .env"),
        }
    }
}


#[derive(Clone, Serialize, Deserialize, Eq, PartialEq, Debug)]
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

#[derive(Clone, Serialize, Deserialize, Default, PartialEq, Eq, Debug)]
pub struct ToAddress {
    pub email: String,
}

#[derive(Clone, Serialize, Deserialize, Default, PartialEq, Eq, Debug)]
pub struct TemplateVariables {
    pub company_info_name: String,
    pub company_info_address: String,
    pub company_info_city: String,
    pub company_info_country: String,
    pub company_info_zip_code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rp_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>
}

impl TemplateVariables {
    pub fn new() -> Self {
        let company_name = env::var("EMAIL_COMPANY_NAME")
            .expect("Failed to find EMAIL_COMPANY_NAME in .env");
        Self {
            company_info_name: company_name,
            company_info_address: "Pilsudzkiego 13D".to_string(),
            company_info_city: "Warsaw".to_string(),
            company_info_country: "Poland".to_string(),
            company_info_zip_code: "03-0000".to_string(),
            name: None,
            token: None,
            email: None,
            rp_name: None,
            code: None,
        }
    }
}


#[derive(Clone, Serialize, Deserialize, PartialEq, Eq, Debug)]
pub struct EmailStructure {
    pub from: FromAddress,
    pub to: Vec<ToAddress>,
    pub template_uuid: String,
    pub template_variables: TemplateVariables
}

impl EmailStructure {

    pub fn new_welcome(name: String, token: String) -> EmailStructure {
        let mut template_variables = TemplateVariables::new();
        template_variables.token = Some(token);
        template_variables.name = Some(name);
        Self {
            from: FromAddress::default(),
            to: vec![],
            template_uuid: EmailType::Welcome.template_id(),
            template_variables,

        }
    }

    pub fn new_email_change(name: String, email: String) -> EmailStructure {
        let mut template_variables = TemplateVariables::new();
        template_variables.email = Some(email);
        template_variables.name = Some(name);
        Self {
            from: FromAddress::default(),
            to: vec![],
            template_uuid: EmailType::EmailChange.template_id(),
            template_variables
        }
    }

    pub fn new_consent(name: String, rp_name: String) -> EmailStructure {
        let mut template_variables = TemplateVariables::new();
        template_variables.rp_name = Some(rp_name);
        template_variables.name = Some(name);
        Self {
            from: FromAddress::default(),
            to: vec![],
            template_uuid: EmailType::NewConsent.template_id(),
            template_variables
        }
    }

    pub fn new_business_login(token: &String) -> EmailStructure {
        let mut template_variables = TemplateVariables::new();
        template_variables.token = Some(token.clone());
        Self {
            from: FromAddress::default(),
            to: vec![],
            template_uuid: EmailType::BusinessLogin.template_id(),
            template_variables
        }
    }

    pub fn business_welcome(name: &String, token: &String) -> EmailStructure {
        let mut email = Self::new_welcome(name.clone(), token.clone());
        email.template_uuid = EmailType::BusinessWelcome.template_id();
        email
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_welcome_email_template_id() {
        env::set_var("EMAIL_WELCOME_TEMPLATE_UUID", "EMAIL_WELCOME_TEMPLATE_UUID");
        assert_eq!(EmailType::Welcome.template_id(), "EMAIL_WELCOME_TEMPLATE_UUID".to_string())
    }

    #[test]
    fn test_business_welcome_email_template_id() {
        env::set_var("EMAIL_BUSINESS_WELCOME_TEMPLATE_UUID", "EMAIL_BUSINESS_WELCOME_TEMPLATE_UUID");
        assert_eq!(EmailType::BusinessWelcome.template_id(), "EMAIL_BUSINESS_WELCOME_TEMPLATE_UUID".to_string())
    }

    #[test]
    fn test_email_change_template_id() {
        env::set_var("EMAIL_CHANGE_TEMPLATE_UUID", "EMAIL_CHANGE_TEMPLATE_UUID");
        assert_eq!(EmailType::EmailChange.template_id(), "EMAIL_CHANGE_TEMPLATE_UUID".to_string())
    }

    #[test]
    fn test_new_consent_template_id() {
        env::set_var("EMAIL_CONSENT_TEMPLATE_UUID", "EMAIL_CONSENT_TEMPLATE_UUID");
        assert_eq!(EmailType::NewConsent.template_id(), "EMAIL_CONSENT_TEMPLATE_UUID".to_string())
    }

    #[test]
    fn test_business_login_template_id() {
        env::set_var("EMAIL_BUSINESS_TEMPLATE_UUID", "EMAIL_BUSINESS_TEMPLATE_UUID");
        assert_eq!(EmailType::BusinessLogin.template_id(), "EMAIL_BUSINESS_TEMPLATE_UUID".to_string())
    }

    #[test]
    fn test_default_from_address() {
        env::set_var("EMAIL_FROM_EMAIL", "EMAIL_FROM_EMAIL");
        env::set_var("EMAIL_FROM_NAME", "EMAIL_FROM_NAME");
        let expected = FromAddress {
            email: "EMAIL_FROM_EMAIL".to_string(),
            name: "EMAIL_FROM_NAME".to_string(),
        };
        let result = FromAddress::default();
        assert_eq!(expected, result);
    }

    #[test]
    fn test_template_variables_default() {
        env::set_var("EMAIL_COMPANY_NAME", "EMAIL_COMPANY_NAME");
        let expected = TemplateVariables {
            company_info_name: "EMAIL_COMPANY_NAME".to_string(),
            company_info_address: "Pilsudzkiego 13D".to_string(),
            company_info_city: "Warsaw".to_string(),
            company_info_country: "Poland".to_string(),
            company_info_zip_code: "03-0000".to_string(),
            ..Default::default()
        };
        let result = TemplateVariables::new();
        assert_eq!(expected, result);
    }

    #[test]
    fn test_email_structure_welcome() {
        env::set_var("EMAIL_WELCOME_TEMPLATE_UUID", "EMAIL_WELCOME_TEMPLATE_UUID");
        env::set_var("EMAIL_COMPANY_NAME", "EMAIL_COMPANY_NAME");
        env::set_var("EMAIL_FROM_EMAIL", "EMAIL_FROM_EMAIL");
        env::set_var("EMAIL_FROM_NAME", "EMAIL_FROM_NAME");
        let name = "name".to_string();
        let token = "token".to_string();
        let mut template_variables = TemplateVariables::new();
        template_variables.token = Some(token.clone());
        template_variables.name = Some(name.clone());
        let expected = EmailStructure {
            from: FromAddress::default(),
            to: vec![],
            template_uuid: EmailType::Welcome.template_id(),
            template_variables,
        };
        let result = EmailStructure::new_welcome(name, token);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_email_structure_new_email() {
        env::set_var("EMAIL_CHANGE_TEMPLATE_UUID", "EMAIL_CHANGE_TEMPLATE_UUID");
        env::set_var("EMAIL_COMPANY_NAME", "EMAIL_COMPANY_NAME");
        env::set_var("EMAIL_FROM_EMAIL", "EMAIL_FROM_EMAIL");
        env::set_var("EMAIL_FROM_NAME", "EMAIL_FROM_NAME");
        let name = "name".to_string();
        let email = "email".to_string();
        let mut template_variables = TemplateVariables::new();
        template_variables.email = Some(email.clone());
        template_variables.name = Some(name.clone());
        let expected = EmailStructure {
            from: FromAddress::default(),
            to: vec![],
            template_uuid: EmailType::EmailChange.template_id(),
            template_variables,
        };
        let result = EmailStructure::new_email_change(name, email);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_email_structure_business_welcome() {
        env::set_var("EMAIL_BUSINESS_WELCOME_TEMPLATE_UUID", "EMAIL_BUSINESS_WELCOME_TEMPLATE_UUID");
        env::set_var("EMAIL_WELCOME_TEMPLATE_UUID", "EMAIL_WELCOME_TEMPLATE_UUID");
        env::set_var("EMAIL_COMPANY_NAME", "EMAIL_COMPANY_NAME");
        env::set_var("EMAIL_FROM_EMAIL", "EMAIL_FROM_EMAIL");
        env::set_var("EMAIL_FROM_NAME", "EMAIL_FROM_NAME");
        let name = "name".to_string();
        let token = "token".to_string();
        let mut template_variables = TemplateVariables::new();
        template_variables.token = Some(token.clone());
        template_variables.name = Some(name.clone());
        let expected = EmailStructure {
            from: FromAddress::default(),
            to: vec![],
            template_uuid: EmailType::BusinessWelcome.template_id(),
            template_variables,
        };
        let result = EmailStructure::business_welcome(&name, &token);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_email_structure_business_login() {
        env::set_var("EMAIL_BUSINESS_TEMPLATE_UUID", "EMAIL_BUSINESS_TEMPLATE_UUID");
        env::set_var("EMAIL_COMPANY_NAME", "EMAIL_COMPANY_NAME");
        env::set_var("EMAIL_FROM_EMAIL", "EMAIL_FROM_EMAIL");
        env::set_var("EMAIL_FROM_NAME", "EMAIL_FROM_NAME");
        let token = "token".to_string();
        let mut template_variables = TemplateVariables::new();
        template_variables.token = Some(token.clone());
        let expected = EmailStructure {
            from: FromAddress::default(),
            to: vec![],
            template_uuid: EmailType::BusinessLogin.template_id(),
            template_variables,
        };
        let result = EmailStructure::new_business_login(&token);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_email_structure_new_consent() {
        env::set_var("EMAIL_CONSENT_TEMPLATE_UUID", "EMAIL_CONSENT_TEMPLATE_UUID");
        env::set_var("EMAIL_COMPANY_NAME", "EMAIL_COMPANY_NAME");
        env::set_var("EMAIL_FROM_EMAIL", "EMAIL_FROM_EMAIL");
        env::set_var("EMAIL_FROM_NAME", "EMAIL_FROM_NAME");
        let rp_name = "rp_name".to_string();
        let name = "name".to_string();
        let mut template_variables = TemplateVariables::new();
        template_variables.name = Some(name.clone());
        template_variables.rp_name = Some(rp_name.clone());
        let expected = EmailStructure {
            from: FromAddress::default(),
            to: vec![],
            template_uuid: EmailType::NewConsent.template_id(),
            template_variables,
        };
        let result = EmailStructure::new_consent(name, rp_name);
        assert_eq!(expected, result);
    }
}
