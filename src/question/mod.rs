use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Clone)]
pub struct Question {
    pub id: Uuid,
    pub question: String,
}

impl Question {
    pub fn new(id: Uuid, question: &str) -> Question {
        Self {
            id,
            question: question.into(),
        }
    }
}
