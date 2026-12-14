use type_safe_onepassword_sdk_unofficial::{Client, Item, ItemId, VaultId};

pub(crate) struct ItemLocation {
    pub(crate) account_id: String,
    pub(crate) vault_id: String,
    pub(crate) item_id: String,
}

impl ItemLocation {
    pub(crate) fn fetch(&self) -> Result<Item, String> {
        let mut client = Client::builder(&self.account_id)
            .integration_name(env!("CARGO_PKG_NAME"))
            .build()
            .map_err(|e| format!("failed to create 1Password Client: {e}"))?;
        client
            .items()
            .get(&VaultId::new(&self.vault_id), &ItemId::new(&self.item_id))
            .map_err(|e| format!("failed to get 1Password item: {e}"))
    }
}
