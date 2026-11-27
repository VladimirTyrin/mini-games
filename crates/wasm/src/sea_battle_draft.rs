use mg_core::CoreRng;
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

/// Encoded `SeaBattlePlaceFleet`: the draft's cells kept and the rest of the fleet placed at random;
/// empty when the rules leave no way to fill it in. The seed comes from the page as two 32-bit
/// halves.
#[wasm_bindgen(js_name = seaBattleFillFleet)]
pub fn sea_battle_fill_fleet(
    draft: &[u8],
    seed_high: u32,
    seed_low: u32,
) -> Result<Vec<u8>, JsError> {
    let draft = proto::SeaBattleFleetDraft::decode(draft)?;
    let mut rng = CoreRng::new((u64::from(seed_high) << 32) | u64::from(seed_low));
    Ok(mg_protocol::sea_battle_fill_fleet(&draft, &mut rng)?
        .map(|fleet| fleet.encode_to_vec())
        .unwrap_or_default())
}
