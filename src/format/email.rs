use crate::error::FmtError;
use serde::{ Serialize, Serializer , Deserialize, Deserializer };

pub enum At {
    Sign,
    Parens,
    Brackets,
    Braces,
    Uscores,
    Colons,
    Periods,
}

impl At {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Sign => "@",
            Self::Parens => "(at)",
            Self::Brackets => "[at]",
            Self::Braces => "{at}",
            Self::Uscores => "_at_",
            Self::Colons => ":at:",
            Self::Periods => ".at.",
        }
    }
    fn iter() -> std::slice::Iter<'static, Self> {
        [
            Self::Sign, Self::Parens, Self::Brackets,
            Self::Braces, Self::Uscores, Self::Colons,
            Self::Periods,
        ].iter()
    }
    pub fn split_str(s: &str) -> Option<(String, String)> {
        let name = s.to_lowercase();
        let sign = Self::iter()
            .find(|s| name.contains(s.as_str()))?;
        let (l, r) = name.split_once(sign
            .as_str())
            .unwrap();
        Some((l.to_string(), r.to_string()))
    }
    pub fn to_sign(self) -> Self {
        Self::Sign
    }
}

impl ToString for At {
    fn to_string(&self) -> String {
        self.as_str().to_string()
    }
}

#[derive(Debug, Clone)]
pub struct EmailAddress {
    local: Vec<u8>,
    sld: Vec<u8>,
    tld: Vec<u8>,
}

impl EmailAddress {
    pub fn new(local: &str, sld: &str, tld: &str) -> Self {
        Self {
            local: local
                .chars()
                .map(|c| c as u8)
                .collect(),
            sld: sld
                .chars()
                .map(|c| c as u8)
                .collect(),
            tld: tld
                .chars()
                .map(|c| c as u8)
                .collect()
        }
    }
    pub fn to_string(&self, at_form: Option<At>) -> String {
        format!("{}{}{}.{}",
            self.local
                .iter()
                .map(|b| *b as char)
                .collect::<String>(),
            at_form
                .unwrap_or(At::Sign)
                .as_str(),
            self.sld
                .iter()
                .map(|b| *b as char)
                .collect::<String>(),
            self.tld
                .iter()
                .map(|b| *b as char)
                .collect::<String>(),
        )
    }
}

pub fn parse_mail(src: &str) -> Result<EmailAddress, FmtError> {
    let (l, d) = At::split_str(src)
        .ok_or(FmtError::ParseMail(src.to_string()))?;
    let mut splits: Vec<&str> = d.split('.')
        .filter(|s| !s.is_empty())
        .collect();
    if splits.len() < 2 {
        Err(FmtError::ParseMail(src.to_string()))
    } else {
        let tld = splits.pop()
            .ok_or(FmtError::ParseMail(src.to_string()))?;
        let sld = splits.join(".");

        Ok(EmailAddress {
            local: l.chars()
                .map(|c| c as u8)
                .collect::<Vec<u8>>(),
            tld: tld.chars()
                .map(|c| c as u8)
                .collect::<Vec<u8>>(),
            sld: sld.chars()
                .map(|c| c as u8)
                .collect::<Vec<u8>>(),
        })
    }
}

#[derive(Debug)]
pub enum MailStr {
    Mail(EmailAddress),
    MungMail(String, EmailAddress),
    Broken(String),
}

impl From<&str> for MailStr {
    fn from(src: &str) -> Self {
        match parse_mail(src) {
            Ok(addr) => {
                if addr.to_string(None) == src.to_lowercase() {
                    Self::Mail(addr)
                } else {
                    Self::MungMail(src.to_string(), addr)
                }
            }
            Err(_) => Self::Broken(src.to_string()),
        }
    }
}

impl From<String> for MailStr {
    fn from(src: String) -> Self {
        Self::from(src.as_str())
    }
}

impl Serialize for MailStr {
    fn serialize<S>(&self, ser: S) -> Result<S::Ok, S::Error>
where S: Serializer
{
        let s = match self {
            Self::Broken(s) => s,
            Self::MungMail(s, _) => s,
            Self::Mail(s) => &s.to_string(None),
        };
        ser.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for MailStr {
    fn deserialize<D>(deser: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>
    {
        let val = String::deserialize(deser)?;
        Ok(MailStr::from(val))
    }
}
