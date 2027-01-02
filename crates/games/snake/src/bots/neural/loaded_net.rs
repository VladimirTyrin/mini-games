use std::sync::OnceLock;

use mg_core::small_net::WrongNetSize;

use super::steering_net::SteeringNet;

/// The network is too big for the page's first load, so the browser brings it in when a player
/// picks the bot; everything else has it built in (the `bundled-net` feature).
static NET: OnceLock<SteeringNet> = OnceLock::new();

/// Makes the `neural` bot able to play. Loading it again changes nothing.
pub fn load_neural_net(bytes: &[u8]) -> Result<(), WrongNetSize> {
    let net = SteeringNet::from_bytes(bytes)?;
    NET.get_or_init(|| net);
    Ok(())
}

pub(crate) fn neural_net() -> Option<&'static SteeringNet> {
    #[cfg(any(test, feature = "bundled-net"))]
    if NET.get().is_none() {
        load_neural_net(include_bytes!("../../../models/neural.bin")).ok()?;
    }
    NET.get()
}
