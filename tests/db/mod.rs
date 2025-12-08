use caox::{db::QuestionDB, question::Question};

mod json;

fn a_question() -> Question {
    Question::new("Question")
}

pub fn it_loads_empty_questions_without_data<T: QuestionDB>(db: T) -> anyhow::Result<()> {
    let res = db.get_all_questions()?;
    assert!(res.is_empty());

    Ok(())
}

pub fn it_loads_questions_with_data<T: QuestionDB>(mut db: T) -> anyhow::Result<()> {
    let a_question = a_question();

    db.add_question(a_question.clone())?;

    let res = db.get_all_questions()?;
    assert_eq!(res, vec![a_question]);

    Ok(())
}

pub fn it_updates_questions<T: QuestionDB>(mut db: T) -> anyhow::Result<()> {
    let mut a_question = a_question();

    db.add_question(a_question.clone())?;

    a_question.question = "Diferent_question".into();
    db.update_question(a_question.clone())?;

    let res = db.get_all_questions();
    assert_eq!(res?, vec![a_question]);

    Ok(())
}

pub fn it_removes_questions<T: QuestionDB>(mut db: T) -> anyhow::Result<()> {
    let a_question = a_question();

    db.add_question(a_question.clone())?;

    let res = db.get_all_questions()?;
    assert_eq!(res, vec![a_question.clone()]);

    db.remove_question(&a_question)?;
    let res = db.get_all_questions()?;
    assert!(res.is_empty());

    Ok(())
}

pub fn it_removes_questions_by_id<T: QuestionDB>(mut db: T) -> anyhow::Result<()> {
    let a_question = a_question();

    db.add_question(a_question.clone())?;
    let res = db.get_all_questions()?;
    assert_eq!(res, vec![a_question.clone()]);

    db.remove_question_by_id(&a_question.id)?;
    let res = db.get_all_questions();
    assert!(res?.is_empty());

    Ok(())
}
