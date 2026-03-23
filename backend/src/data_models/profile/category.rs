use serde::{Deserialize, Serialize};
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

/**
Enum containing all the profile categories
*/
#[derive(Clone, Debug, EnumIter, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ProfileCategory {
    #[default]
    General,
    Gaming,
    Professional,
    Private,
    Hobby,
    Studies,
    Random,
    SelfImprovement,
    #[serde(untagged)]
    Other(String),
}


impl ProfileCategory {
    /// returns the predefined profiles, without the Other variant
    pub fn predefined() -> Vec<Self> {
        let mut all = vec![];
        for cat in ProfileCategory::iter() {
            if let ProfileCategory::Other(_) = cat {
                continue;
            }
            all.push(cat);
        }
        all
    }
}

/**
Converts profiles from string
*/
impl FromStr for ProfileCategory {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "General" => Ok(ProfileCategory::General),
            "Gaming" => Ok(ProfileCategory::Gaming),
            "Professional" => Ok(ProfileCategory::Professional),
            "Private" => Ok(ProfileCategory::Private),
            "Hobby" => Ok(ProfileCategory::Hobby),
            "Studies" => Ok(ProfileCategory::Studies),
            "Self-Improvement" => Ok(ProfileCategory::SelfImprovement),
            "Random" => Ok(ProfileCategory::Random),
            _ => Ok(ProfileCategory::Other(s.to_string())),
        }
    }
}

/**
Converts profiles to string
*/
impl Display for ProfileCategory {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ProfileCategory::General => write!(f, "General"),
            ProfileCategory::Gaming => write!(f, "Gaming"),
            ProfileCategory::Professional => write!(f, "Professional"),
            ProfileCategory::Private => write!(f, "Private"),
            ProfileCategory::Hobby => write!(f, "Hobby"),
            ProfileCategory::Studies => write!(f, "Studies"),
            ProfileCategory::SelfImprovement => write!(f, "Self-improvement"),
            ProfileCategory::Random => write!(f, "Random"),
            ProfileCategory::Other(other_category) => write!(f, "{}", other_category),
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_category_predefined() {
        assert_eq!(ProfileCategory::predefined(), vec![
            ProfileCategory::General,
            ProfileCategory::Gaming,
            ProfileCategory::Professional,
            ProfileCategory::Private,
            ProfileCategory::Hobby,
            ProfileCategory::Studies,
            ProfileCategory::Random,
            ProfileCategory::SelfImprovement,
        ]);
    }
    #[test]
    fn test_category_to_string() {
        assert_eq!(ProfileCategory::General.to_string(), "General".to_string());
        assert_eq!(ProfileCategory::Gaming.to_string(), "Gaming".to_string());
        assert_eq!(ProfileCategory::Professional.to_string(), "Professional".to_string());
        assert_eq!(ProfileCategory::Private.to_string(), "Private".to_string());
        assert_eq!(ProfileCategory::Hobby.to_string(), "Hobby".to_string());
        assert_eq!(ProfileCategory::Studies.to_string(), "Studies".to_string());
        assert_eq!(ProfileCategory::Random.to_string(), "Random".to_string());
        assert_eq!(ProfileCategory::SelfImprovement.to_string(), "Self-improvement".to_string());
        assert_eq!(ProfileCategory::Other("abc".to_string()).to_string(), "abc".to_string());
    }

    #[test]
    fn test_category_from_str() {
        assert_eq!(ProfileCategory::General, ProfileCategory::from_str("General").unwrap());
        assert_eq!(ProfileCategory::Gaming, ProfileCategory::from_str("Gaming").unwrap());
        assert_eq!(ProfileCategory::Professional, ProfileCategory::from_str("Professional").unwrap());
        assert_eq!(ProfileCategory::Private, ProfileCategory::from_str("Private").unwrap());
        assert_eq!(ProfileCategory::Hobby, ProfileCategory::from_str("Hobby").unwrap());
        assert_eq!(ProfileCategory::Studies, ProfileCategory::from_str("Studies").unwrap());
        assert_eq!(ProfileCategory::Random, ProfileCategory::from_str("Random").unwrap());
        assert_eq!(ProfileCategory::SelfImprovement, ProfileCategory::from_str("Self-Improvement").unwrap());
        assert_eq!(ProfileCategory::Other("abc".to_string()), ProfileCategory::from_str("abc").unwrap());
    }
}