use crate::backend::kind::Kind;
use crate::backend::model::Row;
use crate::storage::media::full;

pub const SIZE: f32 = 160.0;

pub fn wanted(row: &Row) -> bool {
    row.kind == Kind::Sticker && row.media.as_ref().is_some_and(|m| full(&m.hash).is_none())
}
