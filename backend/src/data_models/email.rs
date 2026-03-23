use serde::{Deserialize, Serialize};
use crate::configuration::EmailSettings;

/**
Email's from address
*/
#[derive(Clone, Serialize, Deserialize, Eq, PartialEq, Debug)]
pub struct FromAddress {
    pub email: String,
    pub name: String,
}

impl FromAddress {
    /// Generates new FromAddress from email configuration
    /// `email_config` - email settings
    fn from_config(email_config: &EmailSettings) -> Self {
        Self {
            email: email_config.from.clone(),
            name: email_config.name.clone(),
        }
    }
}

/**
Email's TO address
*/
#[derive(Clone, Serialize, Deserialize, Default, PartialEq, Eq, Debug)]
pub struct ToAddress {
    pub email: String,
}

/**
Template information
*/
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
    /// create new TemplateVariables
    pub fn new(email_config: &EmailSettings) -> Self {
        Self {
            company_info_name: email_config.name.clone(),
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

/**
Email structure
*/
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq, Debug)]
pub struct EmailStructure {
    pub from: FromAddress,
    pub to: Vec<ToAddress>,
    pub template_uuid: String,
    pub template_variables: TemplateVariables
}

impl EmailStructure {
    /// create new 'Welcome user' email
    /// * `token` - token to sent in email to finish the registration process
    pub fn new_welcome(name: String, token: String, email_config: &EmailSettings) -> EmailStructure {
        let mut template_variables = TemplateVariables::new(email_config);
        template_variables.token = Some(token);
        template_variables.name = Some(name);
        Self {
            from: FromAddress::from_config(email_config),
            to: vec![],
            template_uuid: email_config.templates.user.welcome.clone(),
            template_variables,

        }
    }

    /// create new 'Email changed' email
    /// * `name` user's name to address
    /// * `email` - new user's email
    /// * `email_config` - email configurations
    pub fn new_email_change(name: String, email: String, email_config: &EmailSettings) -> EmailStructure {
        let mut template_variables = TemplateVariables::new(email_config);
        template_variables.email = Some(email);
        template_variables.name = Some(name);
        Self {
            from: FromAddress::from_config(email_config),
            to: vec![],
            template_uuid: email_config.templates.user.email_change.clone(),
            template_variables
        }
    }

    /// create new 'New consent' email
    /// * `name` user's name to address
    /// * `rp_name` - RP's name
    /// * `email_config` - email configurations
    pub fn new_consent(name: String, rp_name: String, email_config: &EmailSettings) -> EmailStructure {
        let mut template_variables = TemplateVariables::new(email_config);
        template_variables.rp_name = Some(rp_name);
        template_variables.name = Some(name);
        Self {
            from: FromAddress::from_config(email_config),
            to: vec![],
            template_uuid: email_config.templates.user.consent.clone(),
            template_variables
        }
    }

    /// create new 'New login' email for RP 
    /// * `token` code to use during RP's login
    /// * `email_config` - email configurations
    pub fn new_business_login(token: &String, email_config: &EmailSettings) -> EmailStructure {
        let mut template_variables = TemplateVariables::new(email_config);
        template_variables.token = Some(token.clone());
        Self {
            from: FromAddress::from_config(email_config),
            to: vec![],
            template_uuid: email_config.templates.business.login.clone(),
            template_variables
        }
    }

    /// create new 'Welcome' email for RP
    /// * `name` RP's company name
    /// * `token` - code to use during login
    /// * `email_config` - email configurations
    pub fn business_welcome(name: &String, token: &String, email_config: &EmailSettings) -> EmailStructure {
        let mut email = Self::new_welcome(name.clone(), token.clone(), email_config);
        email.template_uuid = email_config.templates.business.welcome.clone();
        email
    }
}

#[cfg(test)]
mod tests {
    use url::Url;
    use crate::configuration::{BusinessTemplateSettings, TemplateSettings, UserTemplateSettings};
    use super::*;

    #[test]
    fn test_default_from_address() {
        let email_config = EmailSettings {
            api_key: "key".to_string(),
            send_url: Url::parse("http://send.me").unwrap(),
            from: "a".to_string(),
            name: "b".to_string(),
            templates: Default::default()
        };
        let expected = FromAddress {
            email: "a".to_string(),
            name: "b".to_string(),
        };
        let result = FromAddress::from_config(&email_config);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_template_variables_default() {
        let email_config = EmailSettings {
            api_key: "key".to_string(),
            send_url: Url::parse("http://send.me").unwrap(),
            from: "a".to_string(),
            name: "b".to_string(),
            templates: Default::default()
        };
        let expected = TemplateVariables {
            company_info_name: "b".to_string(),
            company_info_address: "Pilsudzkiego 13D".to_string(),
            company_info_city: "Warsaw".to_string(),
            company_info_country: "Poland".to_string(),
            company_info_zip_code: "03-0000".to_string(),
            ..Default::default()
        };
        let result = TemplateVariables::new(&email_config);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_email_structure_welcome() {
        let email_config = EmailSettings {
            api_key: "".to_string(),
            send_url: Url::parse("http://send.me").unwrap(),
            from: "a".to_string(),
            name: "b".to_string(),
            templates: TemplateSettings {
                user: UserTemplateSettings {
                    welcome: "welcome".to_string(),
                    ..Default::default()
                },
                ..Default::default()
            }
        };
        let name = "name".to_string();
        let token = "token".to_string();
        let mut template_variables = TemplateVariables::new(&email_config);
        template_variables.token = Some(token.clone());
        template_variables.name = Some(name.clone());
        let expected = EmailStructure {
            from: FromAddress::from_config(&email_config),
            to: vec![],
            template_uuid: "welcome".to_string(),
            template_variables,
        };
        let result = EmailStructure::new_welcome(name, token, &email_config);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_email_structure_new_email() {
        let email_config = EmailSettings {
            api_key: "".to_string(),
            send_url: Url::parse("http://send.me").unwrap(),
            from: "a".to_string(),
            name: "b".to_string(),
            templates: TemplateSettings {
                user: UserTemplateSettings {
                    email_change: "email_change".to_string(),
                    ..Default::default()
                },
                ..Default::default()
            }
        };
        let name = "name".to_string();
        let email = "email".to_string();
        let mut template_variables = TemplateVariables::new(&email_config);
        template_variables.email = Some(email.clone());
        template_variables.name = Some(name.clone());
        let expected = EmailStructure {
            from: FromAddress::from_config(&email_config),
            to: vec![],
            template_uuid: "email_change".to_string(),
            template_variables,
        };
        let result = EmailStructure::new_email_change(name, email, &email_config);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_email_structure_business_welcome() {
        let email_config = EmailSettings {
            api_key: "".to_string(),
            send_url: Url::parse("http://send.me").unwrap(),
            from: "a".to_string(),
            name: "b".to_string(),
            templates: TemplateSettings {
                business: BusinessTemplateSettings {
                    welcome: "welcome_business".to_string(),
                    ..Default::default()
                },
                user: UserTemplateSettings {
                    welcome: "welcome_user".to_string(),
                    ..Default::default()
                }
            }
        };
        let name = "name".to_string();
        let token = "token".to_string();
        let mut template_variables = TemplateVariables::new(&email_config);
        template_variables.token = Some(token.clone());
        template_variables.name = Some(name.clone());
        let expected = EmailStructure {
            from: FromAddress::from_config(&email_config),
            to: vec![],
            template_uuid: "welcome_business".to_string(),
            template_variables,
        };
        let result = EmailStructure::business_welcome(&name, &token, &email_config);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_email_structure_business_login() {
        let email_config = EmailSettings {
            api_key: "".to_string(),
            send_url: Url::parse("http://send.me").unwrap(),
            from: "a".to_string(),
            name: "b".to_string(),
            templates: TemplateSettings {
                business: BusinessTemplateSettings {
                    login: "login".to_string(),
                    ..Default::default()
                },
                ..Default::default()
            }
        };
        let token = "token".to_string();
        let mut template_variables = TemplateVariables::new(&email_config);
        template_variables.token = Some(token.clone());
        let expected = EmailStructure {
            from: FromAddress::from_config(&email_config),
            to: vec![],
            template_uuid: "login".to_string(),
            template_variables,
        };
        let result = EmailStructure::new_business_login(&token, &email_config);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_email_structure_new_consent() {
        let email_config = EmailSettings {
            api_key: "".to_string(),
            send_url: Url::parse("http://send.me").unwrap(),
            from: "a".to_string(),
            name: "b".to_string(),
            templates: TemplateSettings {
                user: UserTemplateSettings {
                    consent: "consent".to_string(),
                    ..Default::default()
                },
                ..Default::default()
            }
        };
        let rp_name = "rp_name".to_string();
        let name = "name".to_string();
        let mut template_variables = TemplateVariables::new(&email_config);
        template_variables.name = Some(name.clone());
        template_variables.rp_name = Some(rp_name.clone());
        let expected = EmailStructure {
            from: FromAddress::from_config(&email_config),
            to: vec![],
            template_uuid: "consent".to_string(),
            template_variables,
        };
        let result = EmailStructure::new_consent(name, rp_name, &email_config);
        assert_eq!(expected, result);
    }
}
