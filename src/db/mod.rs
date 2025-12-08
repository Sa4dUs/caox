use anyhow::Result;
use uuid::Uuid;

use crate::question::Question;

pub mod json_db;

pub trait QuestionDB {
    fn get_all_questions(&self) -> Result<Vec<Question>>;
    fn add_question(&mut self, question: Question) -> Result<()>;
    fn update_question(&mut self, question: Question) -> Result<()>;
    fn remove_question(&mut self, question: &Question) -> Result<()>;
    fn remove_question_by_id(&mut self, id: &Uuid) -> Result<()>;
}
