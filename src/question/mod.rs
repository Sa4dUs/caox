use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Clone)]
pub struct Question {
    pub id: Uuid,
    pub question: String,
}

impl Question {
    pub fn new(question: &str) -> Question {
        Self {
            id: Uuid::new_v4(),
            question: question.into(),
        }
    }
}
