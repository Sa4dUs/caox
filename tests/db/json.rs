use std::fs;

use caox::db::json_db::JsonDB;

use crate::db::{
    it_loads_empty_questions_without_data, it_loads_questions_with_data, it_removes_questions,
    it_removes_questions_by_id, it_updates_questions,
};

fn create_db() -> JsonDB<&'static str> {
    fs::create_dir("./temp").ok();
    JsonDB::new("./temp/app_data.json")
}

fn cleanup() {
    fs::remove_dir_all("./temp").unwrap();
}

fn test<T>(f: T) -> anyhow::Result<()>
where
    T: FnOnce(JsonDB<&'static str>) -> anyhow::Result<()>,
{
    let db = create_db();
    let res = f(db);
    cleanup();
    res
}

#[test]
pub fn json_db_loads_questions() -> anyhow::Result<()> {
    test(it_loads_empty_questions_without_data)
}

#[test]
pub fn json_loads_questions_with_data() -> anyhow::Result<()> {
    test(it_loads_questions_with_data)
}

#[test]
pub fn json_updates_questions() -> anyhow::Result<()> {
    test(it_updates_questions)
}

#[test]
pub fn json_removes_questions() -> anyhow::Result<()> {
    test(it_removes_questions)
}

#[test]
pub fn json_removes_questions_by_id() -> anyhow::Result<()> {
    test(it_removes_questions_by_id)
}
