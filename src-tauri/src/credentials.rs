use keyring::Entry;
use uuid::Uuid;

const SERVICE: &str = "com.typostudio.SSHTunnel";

fn entry(id: Uuid) -> keyring::Result<Entry> {
    Entry::new(SERVICE, &id.to_string())
}

pub fn save_password(id: Uuid, password: &str) -> Result<(), String> {
    entry(id)
        .and_then(|e| e.set_password(password))
        .map_err(|e| e.to_string())
}

pub fn get_password(id: Uuid) -> Option<String> {
    entry(id).ok()?.get_password().ok()
}

pub fn delete_password(id: Uuid) -> Result<(), String> {
    match entry(id).and_then(|e| e.delete_credential()) {
        Ok(_) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

pub fn has_password(id: Uuid) -> bool {
    get_password(id).is_some()
}
