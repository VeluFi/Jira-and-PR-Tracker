use keyring::Entry;
use thiserror::Error;

const KEYCHAIN_SERVICE: &str = "com.jirabugwatcher.macos";
const KEYCHAIN_ACCOUNT: &str = "jira-api-token";
const GITHUB_KEYCHAIN_ACCOUNT: &str = "github-pat";

#[derive(Debug, Error)]
pub enum KeychainError {
    #[error("Keychain error: {0}")]
    Keyring(#[from] keyring::Error),
}

pub fn save_api_token(token: &str) -> Result<(), KeychainError> {
    let entry = Entry::new(KEYCHAIN_SERVICE, KEYCHAIN_ACCOUNT)?;
    entry.set_password(token)?;
    Ok(())
}

pub fn get_api_token() -> Option<String> {
    if let Ok(entry) = Entry::new(KEYCHAIN_SERVICE, KEYCHAIN_ACCOUNT) {
        if let Ok(secret) = entry.get_password() {
            if !secret.trim().is_empty() {
                return Some(secret);
            }
        }
    }
    // Development fallback via environment variable (never exposed to frontend)
    if let Ok(env_token) = std::env::var("JIRA_API_TOKEN") {
        if !env_token.trim().is_empty() {
            return Some(env_token);
        }
    }
    None
}

pub fn delete_api_token() -> Result<(), KeychainError> {
    let entry = Entry::new(KEYCHAIN_SERVICE, KEYCHAIN_ACCOUNT)?;
    match entry.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(KeychainError::Keyring(e)),
    }
}

pub fn get_dev_env_defaults() -> (Option<String>, Option<String>, Option<String>) {
    let _ = dotenvy::dotenv();
    let base_url = std::env::var("JIRA_BASE_URL").ok().filter(|s| !s.trim().is_empty());
    let email = std::env::var("JIRA_EMAIL").ok().filter(|s| !s.trim().is_empty());
    let token = std::env::var("JIRA_API_TOKEN").ok().filter(|s| !s.trim().is_empty());
    (base_url, email, token)
}

pub fn save_github_token(token: &str) -> Result<(), KeychainError> {
    let entry = Entry::new(KEYCHAIN_SERVICE, GITHUB_KEYCHAIN_ACCOUNT)?;
    entry.set_password(token)?;
    Ok(())
}

pub fn get_github_token() -> Option<String> {
    if let Ok(entry) = Entry::new(KEYCHAIN_SERVICE, GITHUB_KEYCHAIN_ACCOUNT) {
        if let Ok(secret) = entry.get_password() {
            if !secret.trim().is_empty() {
                return Some(secret);
            }
        }
    }
    if let Ok(env_token) = std::env::var("GITHUB_TOKEN") {
        if !env_token.trim().is_empty() {
            return Some(env_token);
        }
    }
    None
}

pub fn delete_github_token() -> Result<(), KeychainError> {
    let entry = Entry::new(KEYCHAIN_SERVICE, GITHUB_KEYCHAIN_ACCOUNT)?;
    match entry.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(KeychainError::Keyring(e)),
    }
}
