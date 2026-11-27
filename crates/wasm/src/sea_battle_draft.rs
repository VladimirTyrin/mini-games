use mg_protocol::proto;
use prost::Message;
use wasm_bindgen::prelude::*;

/// Encoded `SeaBattleFleetDraftHints` for an encoded `SeaBattleFleetDraft`: which cells may take
/// the next deck, the ships the cells make, which of the fleet's are on the sea and whether the
/// rest still fits. The editor asks this on every tap instead of repeating the fleet's rules.
#[wasm_bindgen(js_name = seaBattleFleetDraftHints)]
pub fn sea_battle_fleet_draft_hints(draft: &[u8]) -> Result<Vec<u8>, JsError> {
    let draft = proto::SeaBattleFleetDraft::decode(draft)?;
    Ok(mg_protocol::sea_battle_fleet_draft_hints(&draft)?.encode_to_vec())
}
