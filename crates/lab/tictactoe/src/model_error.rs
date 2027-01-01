use std::path::PathBuf;

use mg_tictactoe::WrongWeightCount;

#[derive(Debug, thiserror::Error)]
pub enum ModelError {
    #[error("a network of this shape has {expected} weights, the file holds {found}")]
    NetSize { expected: usize, found: usize },
    #[error("the pattern weights do not fit: {0:?}")]
    LineWeights(WrongWeightCount),
    #[error("cannot read the network {}: {source}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}
