use crate::student;

pub struct Calender {
    days: Vec<DateSchedule>,
}

impl Calender {
    pub fn new() -> Self {
        todo!()
    }
}

pub struct DateSchedule {
    datetime: chrono::DateTime<chrono::Local>,
    class_list: Vec<Class>,
}

pub struct Class {
    subject: Subject,
    members: Vec<student::Person>,
}

pub struct SubjectList {
    list: Vec<Subject>,
}

impl SubjectList {
    pub fn register_new(&mut self, name: String, grade: i32) {
        self.list.push(Subject {
            name,
            target_grade: grade,
        });
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Subject {
    name: String,
    target_grade: i32,
}
