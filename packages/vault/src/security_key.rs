//! Security keys as a way to unlock, through the PRF extension of WebAuthn.

use rsauth::vault::prf::{self, Credential, Setup, Target};
use rsauth::vault::{Header, Keys, OsRandom, Slot, new_id, new_prf_salt};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::error::Failure;
use crate::{Outcome, read, write};

/// Shown by the browser and on the security key.
const NAME: &str = "Inkspace";

/// What the browser asks the security keys of the account for. `site` is the domain of the page.
#[wasm_bindgen(js_name = askForSecurityKey)]
pub fn ask_for_security_key(header: &str, site: &str) -> Outcome<String> {
    let header: Header = read(header)?;
    let targets = Target::slots(site, &header.slots).map_err(Failure::from)?;
    let options = prf::request_options(&mut OsRandom, site, &targets).map_err(Failure::from)?;
    Ok(write(&options)?)
}

/// A security key on its way to become a way to unlock.
#[wasm_bindgen]
pub struct NewSecurityKey {
    site: String,
    salt: Vec<u8>,
    credential_id: Vec<u8>,
    secret: Option<Vec<u8>>,
}

#[wasm_bindgen]
impl NewSecurityKey {
    #[wasm_bindgen(constructor)]
    pub fn new(site: &str) -> Self {
        Self {
            site: site.to_owned(),
            salt: new_prf_salt(&mut OsRandom).to_vec(),
            credential_id: Vec::new(),
            secret: None,
        }
    }

    /// What the browser creates a credential with, on a key that is no way to unlock yet.
    #[wasm_bindgen(js_name = askToCreate)]
    pub fn ask_to_create(&self, header: &str, user_id: &str, username: &str) -> Outcome<String> {
        let header: Header = read(header)?;
        let options = Setup::new(&self.site, NAME, user_id, username)
            .exclude(&header.slots)
            .options(&mut OsRandom, &self.salt)
            .map_err(Failure::from)?;
        Ok(write(&options)?)
    }

    /// Reads the created credential. The key is asked once more with the options that this
    /// returns, because some keys tell another secret when they are created.
    #[wasm_bindgen(js_name = readCreated)]
    pub fn read_created(&mut self, credential: &str) -> Outcome<String> {
        let credential: Credential = read(credential)?;
        self.credential_id = credential.created().map_err(Failure::from)?.credential_id;
        let targets = [self.target()?];
        let options =
            prf::request_options(&mut OsRandom, &self.site, &targets).map_err(Failure::from)?;
        Ok(write(&options)?)
    }

    #[wasm_bindgen(js_name = readAnswer)]
    pub fn read_answer(&mut self, credential: &str) -> Outcome<()> {
        let credential: Credential = read(credential)?;
        let answer = credential.asserted().map_err(Failure::from)?;
        if answer.credential_id != self.credential_id {
            return Err(Failure::MissingWay.into());
        }
        self.secret = Some(answer.output.bytes().to_vec());
        Ok(())
    }
}

impl NewSecurityKey {
    fn target(&self) -> Result<Target, Failure> {
        Ok(Target::new(&self.credential_id, &self.salt)?)
    }

    pub(crate) fn wrap(&self, keys: &Keys, label: &str) -> Result<Slot, Failure> {
        let secret = self.secret.as_deref().ok_or(Failure::MissingWay)?;
        let id = new_id(&mut OsRandom);
        let target = self.target()?;
        Ok(keys.security_key(&mut OsRandom, &id, label, &target, secret, &self.site)?)
    }
}
