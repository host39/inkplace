//! End-to-end encryption of Inkspace Storage in the browser (`docs/adr/009-end-to-end-encryption.md`), as
//! WebAssembly. Keys and formats come from RSAuth. Nothing here talks to a server: the web app does.
//!
//! Vaults and requests cross as the JSON text of the API. A failure is thrown as an `Error` whose
//! `name` is a code and whose message is for people.

mod error;
mod files;
mod security_key;

use rsauth::vault::{
    Change, Header, Keys, OsRandom, RecoveryKey, RetiredKey, Secret, Slot, SlotKind, Standing,
    encoding, new_id, prf, standing, unlock,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::error::Failure;

type Outcome<T> = Result<T, JsValue>;

fn read<T: DeserializeOwned>(json: &str) -> Result<T, Failure> {
    Ok(serde_json::from_str(json)?)
}

fn write<T: Serialize>(value: &T) -> Result<String, Failure> {
    Ok(serde_json::to_string(value)?)
}

/// A recovery key for a new vault, or to replace the one of a vault. Show it once.
#[wasm_bindgen(js_name = newRecoveryKey)]
pub fn new_recovery_key() -> String {
    RecoveryKey::generate(&mut OsRandom).format()
}

/// What the account's vault means to a device without its key: `off` or `locked`. `seen` is the
/// highest epoch that a key checked on this device.
#[wasm_bindgen(js_name = standingWithoutKey)]
pub fn standing_without_key(seen: i32, header: Option<String>) -> Outcome<String> {
    find_standing(None, seen, header.as_deref(), "[]")
}

/// Throws when the server cannot prove what it says. Then nothing may be sent.
fn find_standing(
    keys: Option<&Keys>,
    seen: i32,
    header: Option<&str>,
    retired: &str,
) -> Outcome<String> {
    let header: Option<Header> = header.map(read).transpose()?;
    let retired: Vec<RetiredKey> = read(retired)?;
    // Never `turning_off`: whoever turns encryption off here forgets the key once the server agreed,
    // so nothing has to believe a signed end.
    let found = standing(keys, seen.into(), header.as_ref(), &retired, false);
    let name = match found.map_err(Failure::from)? {
        Standing::Off => "off",
        Standing::Ended => "ended",
        Standing::Locked => "locked",
        Standing::Unlocked => "open",
    };
    Ok(name.to_owned())
}

/// The unlocked key of an account.
#[wasm_bindgen]
pub struct Vault {
    keys: Keys,
}

#[wasm_bindgen]
impl Vault {
    /// A new key for an account that is not encrypted yet.
    pub fn generate() -> Self {
        Self {
            keys: Keys::generate(&mut OsRandom),
        }
    }

    /// `kind` says what `secret` is: `password` with the OPAQUE export key of a sign-in,
    /// `recovery_key`, or `security_key` with the JSON of its answer.
    pub fn unlock(header: &str, kind: &str, secret: &str, seen: i32) -> Outcome<Vault> {
        let header: Header = read(header)?;
        Ok(Self {
            keys: open(&header, kind, secret, seen.into())?,
        })
    }

    /// The key as another tab of this browser exported it.
    pub fn import(text: &str) -> Outcome<Vault> {
        let keys = Keys::import(text).map_err(Failure::from)?;
        Ok(Self { keys })
    }

    pub fn export(&self) -> String {
        self.keys.export().to_string()
    }

    /// What the account's vault means to this device: `locked` for another key, `open`, or `ended`
    /// when there is no vault but a signed end of this key. The server can have refused that end
    /// and kept it, so only the person knows. `retired` lists the keys before the current one.
    pub fn standing(&self, seen: i32, header: Option<String>, retired: &str) -> Outcome<String> {
        find_standing(Some(&self.keys), seen, header.as_deref(), retired)
    }

    #[wasm_bindgen(getter)]
    pub fn kid(&self) -> String {
        self.keys.kid().to_string()
    }

    /// The body of `POST /auth/vault`. The sign-in password and the recovery key unlock it.
    pub fn create(&self, export_key: &str, recovery_key: &str, epoch: i32) -> Outcome<String> {
        let slots = vec![
            self.password_slot(new_id(&mut OsRandom), export_key)?,
            self.recovery_slot(recovery_key)?,
        ];
        let vault = self
            .keys
            .create(slots, epoch.into())
            .map_err(Failure::from)?;
        Ok(write(&vault)?)
    }

    /// The body of `PATCH /auth/vault` that lets the current password unlock the vault, instead of
    /// an earlier one.
    #[wasm_bindgen(js_name = setPassword)]
    pub fn set_password(&self, header: &str, export_key: &str) -> Outcome<String> {
        let header: Header = read(header)?;
        let changes = self.keys.change(&header, None);
        let changes = match header.password() {
            Some(slot) => changes.replace(self.password_slot(slot.id.clone(), export_key)?),
            None => changes.insert(self.password_slot(new_id(&mut OsRandom), export_key)?),
        };
        finish(changes.finish())
    }

    /// The body of `PATCH /auth/vault` that replaces every recovery key with this one.
    #[wasm_bindgen(js_name = setRecoveryKey)]
    pub fn set_recovery_key(&self, header: &str, recovery_key: &str) -> Outcome<String> {
        let header: Header = read(header)?;
        let mut changes = self
            .keys
            .change(&header, None)
            .insert(self.recovery_slot(recovery_key)?);
        for slot in &header.slots {
            if slot.kind == SlotKind::RecoveryKey {
                changes = changes.remove(slot.id.clone());
            }
        }
        finish(changes.finish())
    }

    /// The body of `PATCH /auth/vault` that adds a security key.
    #[wasm_bindgen(js_name = addSecurityKey)]
    pub fn add_security_key(
        &self,
        header: &str,
        key: &security_key::NewSecurityKey,
        label: &str,
    ) -> Outcome<String> {
        let header: Header = read(header)?;
        let slot = key.wrap(&self.keys, label)?;
        finish(self.keys.change(&header, None).insert(slot).finish())
    }

    /// The body of `PATCH /auth/vault` that removes a security key.
    #[wasm_bindgen(js_name = removeSecurityKey)]
    pub fn remove_security_key(&self, header: &str, id: &str) -> Outcome<String> {
        let header: Header = read(header)?;
        let is_key = |slot: &Slot| slot.id == id && slot.kind == SlotKind::SecurityKey;
        if !header.slots.iter().any(is_key) {
            return Err(Failure::MissingWay.into());
        }
        finish(self.keys.change(&header, None).remove(id).finish())
    }

    /// The body of `POST /auth/vault/disable`.
    pub fn disable(&self, header: &str) -> Outcome<String> {
        let header: Header = read(header)?;
        let request = self.keys.disable(&header, None).map_err(Failure::from)?;
        Ok(write(&request)?)
    }
}

impl Vault {
    fn password_slot(&self, id: String, export_key: &str) -> Result<Slot, Failure> {
        let export_key = encoding::decode(export_key, "exportKey")?;
        let slot = self
            .keys
            .password(&mut OsRandom, &id, "Password", &export_key)?;
        Ok(slot)
    }

    fn recovery_slot(&self, recovery_key: &str) -> Result<Slot, Failure> {
        let recovery_key = RecoveryKey::parse(recovery_key)?;
        let id = new_id(&mut OsRandom);
        Ok(self
            .keys
            .recovery(&mut OsRandom, &id, "Recovery Key", &recovery_key)?)
    }
}

fn finish(changed: Result<(Change, Header), rsauth::vault::VaultError>) -> Outcome<String> {
    let (change, _) = changed.map_err(Failure::from)?;
    Ok(write(&change)?)
}

/// Opens the vault with whichever way of this kind fits.
fn open(header: &Header, kind: &str, secret: &str, seen: i64) -> Result<Keys, Failure> {
    match kind {
        "password" => {
            let export_key = encoding::decode(secret, "exportKey")?;
            let secret = Secret::Password(&export_key);
            try_ways(header, SlotKind::Password, &secret, seen)
        }
        "recovery_key" => {
            let recovery_key = RecoveryKey::parse(secret)?;
            let secret = Secret::RecoveryKey(&recovery_key);
            try_ways(header, SlotKind::RecoveryKey, &secret, seen)
        }
        "security_key" => {
            let credential: prf::Credential = read(secret)?;
            Ok(prf::open(header, &credential, Some(seen))?.0)
        }
        _ => Err(Failure::MissingWay),
    }
}

fn try_ways(
    header: &Header,
    kind: SlotKind,
    secret: &Secret<'_>,
    seen: i64,
) -> Result<Keys, Failure> {
    let mut failure = Failure::MissingWay;
    for slot in header.slots.iter().filter(|slot| slot.kind == kind) {
        match unlock(header, &slot.id, secret, Some(seen)) {
            Ok(keys) => return Ok(keys),
            Err(error) => failure = error.into(),
        }
    }
    Err(failure)
}
