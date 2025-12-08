use std::fs;

use caox::db::json_db::JsonDB;

use crate::db::{
    it_loads_empty_questions_without_data, it_loads_questions_with_data, it_removes_questions,
    it_removes_questions_by_id, it_updates_questions,
};

fn create_db() -> JsonDB {
    fs::create_dir("./temp").ok();
    JsonDB::new("./temp")
}

fn cleanup() {
    fs::remove_dir_all("./temp").unwrap();
}

fn test<T: FnOnce(JsonDB)>(f: T) {
    let db = create_db();
    f(db);
    cleanup();
}

#[test]
pub fn json_db_loads_questions() {
    test(it_loads_empty_questions_without_data);
}

#[test]
pub fn json_loads_questions_with_data() {
    test(it_loads_questions_with_data);
}

#[test]
pub fn json_updates_questions() {
    test(it_updates_questions);
}

#[test]
pub fn json_removes_questions() {
    test(it_removes_questions);
}

#[test]
pub fn json_removes_questions_by_id() {
    test(it_removes_questions_by_id);
}
