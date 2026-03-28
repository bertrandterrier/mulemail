use std::path::PathBuf;
use serde::{ Deserialize, Serialize };
use crate::format::email::MailStr;

static MAIL_DIR: &'static str = "$HOME/mails/";
static DATA_HOME: &'static str = "$XDG_DATA_HOME";

#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    #[serde(default)]
    sys: SysConfig,
    #[serde(default)]
    global: Option<GlobConfig>,
    account: Vec<AccConfig>, 
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GlobConfig {
    //pw_guard: Option<String>,
    password: Option<String>,
    host: HostConfig,
}

impl std::default::Default for GlobConfig {
    fn default() -> Self {
        Self {
            password: None,
            host: HostConfig::default(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HostConfig {
    server: Option<String>,
    imap: u32,
    smtp: u32,
}

impl std::default::Default for HostConfig {
    fn default() -> Self {
        Self { server: None, imap: 993_u32, smtp: 578_u32 }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AccConfig {
    mail_dir: Option<PathBuf>,
    address: MailStr,
    name: Option<String>,
    label: Option<String>,
    password: Option<String>,
    //pw_guard: Option<String>,
    host: Option<HostConfig>,
}

impl std::default::Default for AccConfig {
    fn default() -> Self {
        Self {
            mail_dir:  
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SysConfig {
    mail_dir: PathBuf,
    storage: PathBuf,
    cache: PathBuf,
}

impl std::default::Default for SysConfig {
    fn default() -> Self {
        Self {
            mail_dir: PathBuf::from({
                shellexpand::full("$HOME/mails/")
                    .expect("Failed..")
                    .to_string()
            }),
            storage: PathBuf::from({
                shellexpand::full("$XDG_DATA_HOME/mulemail/")
                    .expect("??")
                    .to_string()
            }),
            cache: PathBuf::from({
                shellexpand::full("$XDG_CACHE_HOME/mulemail/")
                    .expect("??")
                    .to_string()
            })
        }
    }
}
