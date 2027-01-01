use std::path::Path;
use std::sync::Arc;

use mg_tictactoe::LineWeights;

use crate::model_error::ModelError;
use crate::net::Net;

/// The trained evaluation of the `lines` bot.
pub fn line_weights() -> Result<LineWeights, ModelError> {
    let (weights, _) = include_bytes!("../models/lines.bin").as_chunks::<2>();
    let weights: Vec<i16> = weights.iter().copied().map(i16::from_le_bytes).collect();
    LineWeights::new(&weights).map_err(ModelError::LineWeights)
}

/// The trained network of the `zero` and `policy` bots.
pub fn net() -> Result<Arc<Net>, ModelError> {
    Net::from_bytes(include_bytes!("../models/net.bin")).map(Arc::new)
}

/// A network that is not (or not yet) the bots' own.
pub fn net_from_file(path: &Path) -> Result<Arc<Net>, ModelError> {
    let bytes = std::fs::read(path).map_err(|source| ModelError::Read {
        path: path.to_owned(),
        source,
    })?;
    Net::from_bytes(&bytes).map(Arc::new)
}
