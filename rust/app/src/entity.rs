//! The original `entity` package.
//!
//! Java objects are shared by reference and mutated through any alias, so
//! each entity is held as `Rc<RefCell<_>>` ([`R`]). `equals`, `toString`
//! and `compareTo` are ported per class through [`JObj`].

use crate::java::text::{left, or_null};
use crate::java::{num, DList, JObj, LocalDate, Queue};
use crate::ui::truncate_string;
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

/// A shared, mutable Java object reference.
pub type R<T> = Rc<RefCell<T>>;

pub fn r<T>(value: T) -> R<T> {
    Rc::new(RefCell::new(value))
}

thread_local! {
    static STUDENT_ID: Cell<i32> = const { Cell::new(0) };
    static TUTOR_ID: Cell<i32> = const { Cell::new(0) };
    static GROUP_NO: Cell<i32> = const { Cell::new(0) };
}

fn increment(counter: &'static std::thread::LocalKey<Cell<i32>>) -> i32 {
    counter.with(|c| {
        let v = c.get().wrapping_add(1);
        c.set(v);
        v
    })
}

/// The last student, tutor and group numbers given out.
pub fn counters() -> (i32, i32, i32) {
    (
        STUDENT_ID.with(Cell::get),
        TUTOR_ID.with(Cell::get),
        GROUP_NO.with(Cell::get),
    )
}

/// Goes on from these numbers.
pub fn set_counters(student: i32, tutor: i32, group: i32) {
    STUDENT_ID.with(|c| c.set(student));
    TUTOR_ID.with(|c| c.set(tutor));
    GROUP_NO.with(|c| c.set(group));
}

pub fn student_id_of(number: i32) -> String {
    format!("S{number:06}")
}

pub fn tutor_id_of(number: i32) -> String {
    format!("T{number:04}")
}

pub fn group_id_of(number: i32) -> String {
    format!("G{number:04}")
}

fn row22(label: &str, value: &str) -> String {
    format!("|{}: {}|\n", left(label, 25), left(value, 22))
}

fn row25(label: &str, value: &str) -> String {
    format!("|{}: {}|\n", left(label, 25), left(value, 25))
}

// ---------------------------------------------------------------- Course

pub struct Course {
    pub course_code: String,
    pub course_name: String,
    pub course_type: String,
    pub price: f64,
    pub credit_hour: i32,
}

impl Course {
    pub fn new(code: &str, name: &str, kind: &str, price: f64, credit_hour: i32) -> R<Self> {
        r(Self {
            course_code: code.to_string(),
            course_name: name.to_string(),
            course_type: kind.to_string(),
            price,
            credit_hour,
        })
    }
}

impl JObj for R<Course> {
    fn jeq(&self, other: &Self) -> bool {
        Rc::ptr_eq(self, other)
    }
    fn jstr(&self) -> String {
        "entity.Course@0".to_string()
    }
}

// ---------------------------------------------------------------- Faculty

pub struct Faculty {
    pub faculty_id: String,
    pub faculty_name: String,
    pub course_list: DList<R<Course>>,
    pub course_material_list: DList<String>,
    pub programme_list: DList<R<Programme>>,
    pub programme_course_list: DList<R<ProgrammeCourseAssociation>>,
}

impl Faculty {
    pub fn new(id: &str, name: &str) -> R<Self> {
        r(Self {
            faculty_id: id.to_string(),
            faculty_name: name.to_string(),
            course_list: DList::new(),
            course_material_list: DList::new(),
            programme_list: DList::new(),
            programme_course_list: DList::new(),
        })
    }
}

impl JObj for R<Faculty> {
    fn jeq(&self, other: &Self) -> bool {
        Rc::ptr_eq(self, other)
    }
    fn jstr(&self) -> String {
        "entity.Faculty@0".to_string()
    }
}

// ---------------------------------------------------------------- Programme

pub struct Programme {
    pub programme_id: String,
    pub programme_name: String,
    pub tutorial_group_list: DList<R<TutorialGroup>>,
    pub waiting_list_queue: Queue<R<Student>>,
}

impl Programme {
    pub fn new(id: &str, name: &str) -> R<Self> {
        r(Self {
            programme_id: id.to_string(),
            programme_name: name.to_string(),
            tutorial_group_list: DList::new(),
            waiting_list_queue: Queue::new(),
        })
    }
}

impl JObj for R<Programme> {
    fn jeq(&self, other: &Self) -> bool {
        Rc::ptr_eq(self, other)
    }
    fn jstr(&self) -> String {
        let p = self.borrow();
        format!(
            "Programme{{programmeId={}, tutorialGroupList={}}}",
            p.programme_id,
            p.tutorial_group_list.to_jstring()
        )
    }
}

// ------------------------------------------------- ProgrammeCourseAssociation

pub struct ProgrammeCourseAssociation {
    pub programme_id: String,
    pub course_code: String,
    pub course_type: String,
}

impl ProgrammeCourseAssociation {
    pub fn new(programme_id: &str, course_code: &str, course_type: &str) -> R<Self> {
        r(Self {
            programme_id: programme_id.to_string(),
            course_code: course_code.to_string(),
            course_type: course_type.to_string(),
        })
    }
}

impl JObj for R<ProgrammeCourseAssociation> {
    fn jeq(&self, other: &Self) -> bool {
        Rc::ptr_eq(self, other)
    }
    fn jstr(&self) -> String {
        "entity.ProgrammeCourseAssociation@0".to_string()
    }
}

// ---------------------------------------------------------------- Registrant

pub const DEFAULT_REGIS_FEE: f64 = 60.00;

#[derive(Clone)]
pub struct Registrant {
    pub name: String,
    pub email: String,
    pub chosen_programme: String,
    pub registration_date: LocalDate,
    pub gender: String,
    pub high_school_result: f64,
    pub registration_fee: f64,
    pub regis_fee_status: bool,
    pub regis_fee_due_date: LocalDate,
}

impl Registrant {
    pub fn new(
        name: &str,
        email: &str,
        programme: &str,
        registration_date: LocalDate,
        gender: &str,
        high_school_result: f64,
        regis_fee_status: bool,
    ) -> Self {
        Self {
            name: name.to_string(),
            email: email.to_string(),
            chosen_programme: programme.to_string(),
            registration_date,
            gender: gender.to_string(),
            high_school_result,
            registration_fee: DEFAULT_REGIS_FEE,
            regis_fee_status,
            regis_fee_due_date: registration_date.plus_days(14),
        }
    }

    /// `Registrant.toString()`.
    pub fn to_jstring(&self) -> String {
        format!(
            "| {} | {} | {} | {} |",
            left(&self.name, 20),
            left(&truncate_string(&self.email, 20), 20),
            left(&self.chosen_programme, 10),
            left(&self.registration_date.to_string(), 20)
        )
    }

    fn detail_rows(&self) -> String {
        let mut sb = String::new();
        sb.push_str(&row22(" Name", &self.name));
        sb.push_str(&row22(" Email", &truncate_string(&self.email, 20)));
        sb.push_str(&row22(" Chosen Program", &self.chosen_programme));
        sb.push_str(&row22(
            " Registration Date",
            &self.registration_date.format_dmy(),
        ));
        sb.push_str(&row22(" Gender", &self.gender));
        sb.push_str(&row22(
            " High School Result",
            &num::fixed(self.high_school_result, 1),
        ));
        sb.push_str(&row22(
            " Registration Fee Payment",
            if self.regis_fee_status {
                "Paid"
            } else {
                "Unpaid"
            },
        ));
        sb
    }

    /// `Registrant.details()`.
    pub fn details(&self) -> String {
        let mut sb = String::new();
        sb.push_str("              [Registrant Information]\n");
        sb.push_str("|=================================================\\\n");
        sb.push_str(&self.detail_rows());
        sb.push_str("\\=================================================|\n");
        sb
    }
}

impl JObj for R<Registrant> {
    fn jeq(&self, other: &Self) -> bool {
        Rc::ptr_eq(self, other) || self.borrow().name == other.borrow().name
    }
    fn jstr(&self) -> String {
        self.borrow().to_jstring()
    }
    fn jcmp(&self, other: &Self) -> i32 {
        self.borrow()
            .registration_date
            .compare_to(other.borrow().registration_date)
    }
}

// ---------------------------------------------------------------- Student

pub struct Student {
    pub reg: Registrant,
    pub student_id: String,
    pub admission_date: LocalDate,
    pub tuition_fee: f64,
    pub tuition_fee_status: bool,
    pub tuition_fee_due_date: Option<LocalDate>,
}

impl Student {
    /// `new Student(registrant)`.
    pub fn from_registrant(registrant: &Registrant) -> R<Self> {
        let reg = Registrant::new(
            &registrant.name,
            &registrant.email,
            &registrant.chosen_programme,
            registrant.registration_date,
            &registrant.gender,
            registrant.high_school_result,
            registrant.regis_fee_status,
        );
        let id = increment(&STUDENT_ID);
        r(Self {
            reg,
            student_id: student_id_of(id),
            admission_date: LocalDate::now(),
            tuition_fee: 0.0,
            tuition_fee_status: true,
            tuition_fee_due_date: None,
        })
    }

    /// `Student.toString()`.
    pub fn to_jstring(&self) -> String {
        format!(
            "| {} | {} | {} | {} |",
            left(&self.reg.name, 20),
            left(&self.student_id, 10),
            left(&self.reg.chosen_programme, 10),
            left(&self.reg.registration_date.to_string(), 20)
        )
    }

    /// `Student.details()`.
    pub fn details(&self) -> String {
        let mut sb = String::new();
        sb.push_str("               [Student Information]\n");
        sb.push_str("|=================================================\\\n");
        sb.push_str(&self.reg.detail_rows());
        sb.push_str(&row22(" Student ID", &self.student_id));
        sb.push_str(&format!(
            "|{}: ${}|\n",
            left(" Tuition Fee", 25),
            left(&num::fixed(self.tuition_fee, 2), 21)
        ));
        sb.push_str(&row22(
            " Tuition Fee Payment",
            if self.tuition_fee_status {
                "Paid"
            } else {
                "Unpaid"
            },
        ));
        sb.push_str("\\=================================================|\n");
        sb
    }
}

impl JObj for R<Student> {
    fn jeq(&self, other: &Self) -> bool {
        Rc::ptr_eq(self, other) || self.borrow().student_id == other.borrow().student_id
    }
    fn jstr(&self) -> String {
        self.borrow().to_jstring()
    }
    fn jcmp(&self, other: &Self) -> i32 {
        self.borrow()
            .reg
            .registration_date
            .compare_to(other.borrow().reg.registration_date)
    }
}

/// The IDs of these students, to look one up fast.
pub fn ids_of(students: &DList<R<Student>>) -> HashSet<String> {
    let mut ids = HashSet::new();
    for student in students.iter() {
        ids.insert(student.borrow().student_id.clone());
    }
    ids
}

/// `DoublyLinkedList.combine(list1, list2)`: the first list, and what only
/// the second one has. The Java uses it only for students.
pub fn combine(list1: &DList<R<Student>>, list2: &DList<R<Student>>) -> DList<R<Student>> {
    let result = DList::new();
    for student in list1.iter() {
        result.add(student);
    }
    let mut ids = ids_of(list1);
    for student in list2.iter() {
        let id = student.borrow().student_id.clone();
        if ids.insert(id) {
            result.add(student);
        }
    }
    result
}

// ------------------------------------------------- StudentCourseAssociation

pub struct StudentCourseAssociation {
    pub student_id: String,
    pub course_code: String,
    pub course_type: String,
    pub price: f64,
    pub register_date: LocalDate,
    pub removed_date: Option<LocalDate>,
}

impl StudentCourseAssociation {
    pub fn new(student_id: &str, course_code: &str, course_type: &str, price: f64) -> R<Self> {
        r(Self {
            student_id: student_id.to_string(),
            course_code: course_code.to_string(),
            course_type: course_type.to_string(),
            price,
            register_date: LocalDate::now(),
            removed_date: None,
        })
    }
}

impl JObj for R<StudentCourseAssociation> {
    fn jeq(&self, other: &Self) -> bool {
        Rc::ptr_eq(self, other)
    }
    fn jstr(&self) -> String {
        let s = self.borrow();
        format!(
            "| {} | {} | {} | {} | {} | {} |",
            left(&s.student_id, 10),
            left(&s.course_code, 15),
            left(&s.course_type, 10),
            left(&num::double_to_string(s.price), 10),
            left(&s.register_date.to_string(), 15),
            left(&crate::java::date::opt_to_string(s.removed_date), 15)
        )
    }
    fn jcmp(&self, other: &Self) -> i32 {
        self.borrow()
            .register_date
            .compare_to(other.borrow().register_date)
    }
}

// ---------------------------------------------------------------- Tutor

pub struct Tutor {
    pub tutor_id: String,
    pub tutor_name: String,
    pub tutor_age: i32,
    pub gender: String,
    pub education_level: String,
}

impl Tutor {
    /// `new Tutor(tutorId, ...)`: the given id is ignored and a new one
    /// generated, as in the original.
    pub fn new(name: &str, age: i32, gender: &str, education_level: &str) -> R<Self> {
        let id = increment(&TUTOR_ID);
        r(Self {
            tutor_id: tutor_id_of(id),
            tutor_name: name.to_string(),
            tutor_age: age,
            gender: gender.to_string(),
            education_level: education_level.to_string(),
        })
    }

    /// `details(...)`: of someone who may become a tutor, and so has no ID yet.
    pub fn details(name: &str, age: i32, gender: &str, education_level: &str) -> String {
        let mut sb = String::new();
        sb.push_str("                Tutor Information\n");
        sb.push_str("/-------------------------------------------------\\\n");
        sb.push_str(&row22(" Tutor Name", &truncate_string(name, 22)));
        sb.push_str(&row22(" Age", &age.to_string()));
        sb.push_str(&row22(" Gender", gender));
        sb.push_str(&row22(" Education Level", education_level));
        sb.push_str("\\-------------------------------------------------/\n");
        sb
    }
}

impl JObj for R<Tutor> {
    fn jeq(&self, other: &Self) -> bool {
        Rc::ptr_eq(self, other)
    }
    fn jstr(&self) -> String {
        "entity.Tutor@0".to_string()
    }
}

// ------------------------------------------------- TutorCourseAssociation

pub struct TutorCourseAssociation {
    pub tutor_id: String,
    pub course_code: String,
    pub tutor_type: String,
}

impl TutorCourseAssociation {
    pub fn new(tutor_id: &str, course_code: &str, tutor_type: &str) -> R<Self> {
        r(Self {
            tutor_id: tutor_id.to_string(),
            course_code: course_code.to_string(),
            tutor_type: tutor_type.to_string(),
        })
    }

    pub fn details(&self) -> String {
        let mut sb = String::new();
        sb.push_str("          Add tutor to courses Information\n");
        sb.push_str("/-------------------------------------------------\\\n");
        sb.push_str(&row22(" Tutor Id", &self.tutor_id));
        sb.push_str(&row22(" Course Code", &self.course_code));
        sb.push_str(&row22(" Tutor Type", &self.tutor_type));
        sb.push_str("\\-------------------------------------------------/\n");
        sb
    }
}

impl JObj for R<TutorCourseAssociation> {
    fn jeq(&self, other: &Self) -> bool {
        Rc::ptr_eq(self, other)
    }
    fn jstr(&self) -> String {
        "entity.TutorCourseAssociation@0".to_string()
    }
}

// ------------------------------------------------- TutorTutorialGrpAssociation

pub struct TutorTutorialGrpAssociation {
    pub group_id: String,
    pub tutor_id: String,
}

impl TutorTutorialGrpAssociation {
    pub fn new(group_id: &str, tutor_id: &str) -> R<Self> {
        r(Self {
            group_id: group_id.to_string(),
            tutor_id: tutor_id.to_string(),
        })
    }

    pub fn details(&self) -> String {
        let mut sb = String::new();
        sb.push_str("       Add tutor to tutorial Group Information\n");
        sb.push_str("/-------------------------------------------------\\\n");
        sb.push_str(&row22(" Tutor Id", &self.tutor_id));
        sb.push_str(&row22(" Tutorial Group No:", &self.group_id));
        sb.push_str("\\-------------------------------------------------/\n");
        sb
    }
}

impl JObj for R<TutorTutorialGrpAssociation> {
    fn jeq(&self, other: &Self) -> bool {
        Rc::ptr_eq(self, other)
    }
    fn jstr(&self) -> String {
        "entity.TutorTutorialGrpAssociation@0".to_string()
    }
}

// ---------------------------------------------------------------- TutorialGroup

pub struct TutorialGroup {
    pub group_id: String,
    pub capacity: i32,
    pub group_rep: Option<R<Student>>,
    pub enrolled_students: DList<R<Student>>,
    pub programme_id: String,
}

impl TutorialGroup {
    /// `new TutorialGroup(programmeId)`: next generated `G%04d` id.
    pub fn new(programme_id: &str) -> R<Self> {
        let no = increment(&GROUP_NO);
        r(Self {
            group_id: group_id_of(no),
            capacity: 24,
            group_rep: None,
            enrolled_students: DList::new(),
            programme_id: programme_id.to_string(),
        })
    }

    fn rep_name(&self) -> String {
        match &self.group_rep {
            Some(s) => s.borrow().reg.name.clone(),
            None => "No Group Representative".to_string(),
        }
    }

    pub fn to_jstring(&self) -> String {
        format!(
            "| {} | {} | {} | {} | {} |",
            left(&self.group_id, 8),
            left(&self.capacity.to_string(), 10),
            left(&self.rep_name(), 30),
            left(&self.enrolled_students.size().to_string(), 20),
            left(&self.programme_id, 10)
        )
    }

    pub fn details(&self) -> String {
        let mut sb = String::new();
        sb.push_str("             Tutorial Group Information\n");
        sb.push_str("/----------------------------------------------------\\\n");
        sb.push_str(&row25(" Group ID", &self.group_id));
        sb.push_str(&row25(" Capacity", &self.capacity.to_string()));
        sb.push_str(&row25(" Group Representative", &self.rep_name()));
        sb.push_str(&row25(
            " Students Enrolled",
            &self.enrolled_students.size().to_string(),
        ));
        sb.push_str(&row25(" Program", &self.programme_id));
        sb.push_str("\\----------------------------------------------------/\n");
        sb
    }
}

impl JObj for R<TutorialGroup> {
    fn jeq(&self, other: &Self) -> bool {
        Rc::ptr_eq(self, other)
    }
    fn jstr(&self) -> String {
        self.borrow().to_jstring()
    }
    fn jcmp(&self, other: &Self) -> i32 {
        self.borrow()
            .group_id
            .jcmp(&other.borrow().group_id.clone())
    }
}

// ------------------------------------------------- TutorialGrpCourseAssociation

pub struct TutorialGrpCourseAssociation {
    pub group_id: String,
    pub course_code: String,
    pub tutor_id: Option<String>,
}

impl TutorialGrpCourseAssociation {
    pub fn new(group_id: &str, course_code: &str, tutor_id: Option<&str>) -> R<Self> {
        r(Self {
            group_id: group_id.to_string(),
            course_code: course_code.to_string(),
            tutor_id: tutor_id.map(str::to_string),
        })
    }

    pub fn details(&self) -> String {
        let mut sb = String::new();
        sb.push_str("       Add tutor to tutorial Group Information\n");
        sb.push_str("/-------------------------------------------------\\\n");
        sb.push_str(&row22(" Tutorial Group No:", &self.group_id));
        sb.push_str(&row22(" Course Code:", &self.course_code));
        sb.push_str(&row22(" Tutor Id", &or_null(self.tutor_id.as_deref())));
        sb.push_str("\\-------------------------------------------------/\n");
        sb
    }
}

impl JObj for R<TutorialGrpCourseAssociation> {
    fn jeq(&self, other: &Self) -> bool {
        Rc::ptr_eq(self, other)
    }
    fn jstr(&self) -> String {
        let a = self.borrow();
        format!(
            "TutorialGrpCourseAssociation{{groupId={}, CourseCode={}, tutorid={}}}",
            a.group_id,
            a.course_code,
            or_null(a.tutor_id.as_deref())
        )
    }
}

// ---------------------------------------------------------------- Filter

pub struct Filter {
    pub programme_filter: DList<String>,
    pub min_fee_filter: f64,
    pub max_fee_filter: f64,
    pub payment_status_filter: String,
    pub course_filter: Option<DList<String>>,
}
