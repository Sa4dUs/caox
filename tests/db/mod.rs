use caox::{db::QuestionDB, question::Question};
use uuid::Uuid;

mod json;

fn a_question() -> Question {
    Question::new(Uuid::new_v4(), "Question")
}

pub fn it_loads_empty_questions_without_data<T: QuestionDB>(db: T) {
    let res = db.get_all_questions();
    assert!(res.unwrap().is_empty());
}

pub fn it_loads_questions_with_data<T: QuestionDB>(mut db: T) {
    let a_question = a_question();
    let res = db.add_question(a_question.clone());
    assert!(res.is_ok());
    let res = db.get_all_questions();
    assert_eq!(res.unwrap(), vec![a_question]);
}

pub fn it_updates_questions<T: QuestionDB>(mut db: T) {
    let mut a_question = a_question();
    let res = db.add_question(a_question.clone());
    assert!(res.is_ok());
    a_question.question = "Diferent_question".into();
    let res = db.update_question(a_question.clone());
    assert!(res.is_ok());
    let res = db.get_all_questions();
    assert_eq!(res.unwrap(), vec![a_question]);
}

pub fn it_removes_questions<T: QuestionDB>(mut db: T) {
    let a_question = a_question();
    let res = db.add_question(a_question.clone());
    assert!(res.is_ok());
    let res = db.get_all_questions();
    assert_eq!(res.unwrap(), vec![a_question.clone()]);
    let res = db.remove_question(&a_question);
    assert!(res.is_ok());
    let res = db.get_all_questions();
    assert!(res.unwrap().is_empty());
}

pub fn it_removes_questions_by_id<T: QuestionDB>(mut db: T) {
    let a_question = a_question();
    let res = db.add_question(a_question.clone());
    assert!(res.is_ok());
    let res = db.get_all_questions();
    assert_eq!(res.unwrap(), vec![a_question.clone()]);
    let res = db.remove_question_by_id(&a_question.id);
    assert!(res.is_ok());
    let res = db.get_all_questions();
    assert!(res.unwrap().is_empty());
}
