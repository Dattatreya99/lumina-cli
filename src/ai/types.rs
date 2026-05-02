use serde::{Deserialize, Serialize};

/// A structured command suggestion returned by the AI.
#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct CommandSuggestion {
    pub command: String,
    pub explanation: String,
    pub risk_level: String,
}

/// Tracks the current state of the AI assistant pane.
#[derive(Debug, Clone, PartialEq)]
pub enum AiMode {
    /// Waiting for user input.
    Idle,
    /// AI query is in-flight.
    Processing,
    /// A suggestion has arrived and awaits user confirmation.
    Confirming,
}
