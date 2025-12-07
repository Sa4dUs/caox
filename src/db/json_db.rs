use std::fs;

use anyhow::Result;
use tracing::info;
use uuid::Uuid;

use crate::{db::QuestionDB, question::Question};

pub struct JsonDB {
    path: String,
}

impl JsonDB {
    pub fn new(path: &str) -> JsonDB {
        let path = format!("{path}/app_data.json");
        Self{
            path
        }
    }

    fn save(&self, data: &Vec<Question>) -> Result<()> {
        let data_json = serde_json::to_string_pretty(&data)?;
        fs::write(&self.path, data_json);
        Ok(())
    }
}

impl QuestionDB for JsonDB {
    fn get_all_questions(&self) -> Result<Vec<Question>> {
        match fs::read_to_string(&self.path) {
            Ok(data) => {
                info!("Loading existing app_data.json");
                Ok(serde_json::from_str::<Vec<Question>>(&data)?)
            }
            Err(_) => {
                info!("{} not found, creating default app_data.json", self.path);
                let data: Vec<Question> = Vec::new();
                self.save(&data)?;
                Ok(data)
            }
        }
    }

    fn add_question(&mut self, question: Question) -> Result<()> {
        let mut questions = self.get_all_questions()?;
        questions.push(question);
        self.save(&questions)

    }

    fn update_question(&mut self, question: Question) -> Result<()> {
        let mut questions = self.get_all_questions()?;
        for q in &mut questions {
            if q.id == question.id {
                *q = question;
                break;
            }
        }
        self.save(&questions)
    }

    fn remove_question(&mut self, question: &Question) -> Result<()> {
        let mut questions = self.get_all_questions()?;
        questions.retain(|q| q != question);
        self.save(&questions)
    }

    fn remove_question_by_id(&mut self, id: Uuid) -> Result<()> {
        let mut questions = self.get_all_questions()?;
        questions.retain(|q| q.id != id);
        self.save(&questions)
    }
}