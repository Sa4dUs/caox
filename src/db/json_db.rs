use std::{fmt::Debug, fs, path::Path};

use anyhow::Result;
use tracing::info;
use uuid::Uuid;

use crate::{db::QuestionDB, question::Question};

pub struct JsonDB<T: AsRef<Path>> {
    path: T,
}

impl<T> JsonDB<T>
where
    T: AsRef<Path> + Debug,
{
    pub fn new(path: T) -> JsonDB<T> {
        Self { path }
    }

    fn save(&self, data: &[Question]) -> Result<()> {
        let data_json = serde_json::to_string_pretty(&data)?;
        fs::write(&self.path, data_json)?;
        Ok(())
    }
}

impl<T> QuestionDB for JsonDB<T>
where
    T: AsRef<Path> + Debug,
{
    fn get_all_questions(&self) -> Result<Vec<Question>> {
        match fs::read_to_string(&self.path) {
            Ok(data) => {
                info!("Loading existing file");
                Ok(serde_json::from_str::<Vec<Question>>(&data)?)
            }
            Err(_) => {
                info!("{:?} not found, creating default file", self.path);
                let data = Vec::new();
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

        if let Some(q) = questions.iter_mut().find(|q| q.id == question.id) {
            *q = question;
        }

        self.save(&questions)
    }

    fn remove_question(&mut self, question: &Question) -> Result<()> {
        let mut questions = self.get_all_questions()?;
        questions.retain(|q| q != question);
        self.save(&questions)
    }

    fn remove_question_by_id(&mut self, id: &Uuid) -> Result<()> {
        let mut questions = self.get_all_questions()?;
        questions.retain(|q| q.id != *id);
        self.save(&questions)
    }
}
