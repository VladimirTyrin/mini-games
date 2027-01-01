use std::sync::OnceLock;

use mg_core::small_net::WrongNetSize;

use super::policy_net::PolicyNet;

/// The network is too big for the page's first load, so the browser brings it in when a player
/// picks the bot; everything else has it built in (the `bundled-net` feature).
static NET: OnceLock<PolicyNet> = OnceLock::new();

/// Makes [`IntuitionBot`](super::IntuitionBot) able to play. Loading it again changes nothing.
pub fn load_intuition_net(bytes: &[u8]) -> Result<(), WrongNetSize> {
    let net = PolicyNet::from_bytes(bytes)?;
    NET.get_or_init(|| net);
    Ok(())
}

pub(crate) fn intuition_net() -> Option<&'static PolicyNet> {
    #[cfg(any(test, feature = "bundled-net"))]
    if NET.get().is_none() {
        load_intuition_net(include_bytes!("../../../models/intuition.bin")).ok()?;
    }
    NET.get()
}
