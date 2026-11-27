use anyhow::Result;
use whatsapp_rust::prelude::*;
use whatsapp_rust::{async_trait, HistorySyncDurabilityHook, HistorySyncKey, HistorySyncMetadata};

use crate::storage::pending;

pub struct Journal;

fn key(key: &HistorySyncKey) -> [&str; 3] {
    [&key.chat, &key.sender, &key.id]
}

#[async_trait]
impl HistorySyncDurabilityHook for Journal {
    async fn on_notification(&self, k: &HistorySyncKey, _: &HistorySyncMetadata<'_>, notification: &[u8]) -> Result<()> {
        Ok(pending::keep(key(k), notification)?)
    }

    async fn on_compressed_chunk(&self, k: &HistorySyncKey, _: &HistorySyncMetadata<'_>, _: &[u8]) -> Result<()> {
        Ok(pending::done(key(k))?)
    }
}

pub async fn resume(client: &std::sync::Arc<Client>) {
    for ([chat, sender, id], notification) in pending::waiting() {
        if let Err(e) = client.replay_history_sync_notification(&HistorySyncKey::new(chat, sender, id), &notification).await {
            log::warn!("history resume: {e}");
        }
    }
}
