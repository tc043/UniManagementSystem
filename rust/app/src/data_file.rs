//! `dao.DataFile`, `DataWriter` and `DataReader`: keep the data in a text file between runs. Each line is
//! one thing, with a tab between its fields, and the first field says what it
//! is. `make_text` shows them all, in order.

use crate::dao;
use crate::entity::{
    counters, group_id_of, r, set_counters, student_id_of, tutor_id_of, Course, Faculty, Programme,
    ProgrammeCourseAssociation, Registrant, Student, StudentCourseAssociation, Tutor,
    TutorCourseAssociation, TutorTutorialGrpAssociation, TutorialGroup,
    TutorialGrpCourseAssociation, R,
};
use crate::java::file::{self, Contents};
use crate::java::num::{double_to_string, parse_double, parse_int};
use crate::java::{stop, DList, LocalDate, Queue};
use crate::ui;
use crate::university::University;
use std::collections::{HashMap, HashSet};

/// The second field of the first line.
const VERSION: &str = "1";
/// How many faculties there are. The menus are written for them.
const FACULTIES: i32 = 2;
/// Stands for Java's `null`.
const MISSING: &str = "\\-";
/// How many fields a person takes.
const PERSON: usize = 9;

// =============================================================== The session

/// The file of this session.
pub struct DataFile {
    name: String,
    university: University,
    /// The text last saved, or that of the data the program started with.
    saved_text: String,
    /// Whether the file held that text when this session last used it. If
    /// not, there was no file.
    is_on_disk: bool,
    has_saved: bool,
    /// Whether the last try to save failed.
    pub has_failed: bool,
    has_warned: bool,
    has_told_of_change: bool,
}

/// The data to start with: what the file holds, or the sample data when there
/// is no file. Ends the program when the file can't be used.
pub fn open() -> University {
    let Some(name) = file::data_name() else {
        return dao::initialize_university();
    };
    let (university, saved_text, is_on_disk) = match file::read(&name) {
        Contents::Missing => {
            let university = dao::initialize_university();
            let text = make_text(&university);
            (university, text, false)
        }
        Contents::Unreadable => {
            ui::message(&format!(
                "{name} could not be read. Move it away to start with the sample data."
            ));
            stop();
        }
        Contents::Bytes(bytes) => match load(&bytes) {
            Ok(university) => {
                ui::message(&format!("Loaded the data in {name}."));
                // `load` has seen to it that `make_text` gives this again.
                (university, lossy(&bytes), true)
            }
            Err(line) => {
                ui::message(&format!(
                    "Line {line} of {name} is damaged. Repair it, or move the file away to start with the sample data."
                ));
                stop();
            }
        },
    };
    file::keep(DataFile {
        name,
        saved_text,
        university: university.clone(),
        is_on_disk,
        has_saved: false,
        has_failed: false,
        has_warned: false,
        has_told_of_change: false,
    });
    // After the file was compared, so this counts as a change.
    let count = university.clear_places();
    if count > 0 {
        ui::message(&format!(
            "{count} student(s) who are not on the roll left their tutorial group or waiting list."
        ));
    }
    let count = university.clear_history();
    if count > 0 {
        ui::message(&format!(
            "{count} student(s) were marked as placed, but are in no tutorial group or waiting list. The mark is gone."
        ));
    }
    university
}

/// Saves the data if it has changed.
pub fn save() {
    file::with_open(DataFile::save_changes);
}

/// At the end of the program: says what became of the changes.
pub fn report() {
    file::with_open(DataFile::say_what_is_saved);
}

impl DataFile {
    fn save_changes(&mut self) {
        let text = make_text(&self.university);
        if text == self.saved_text {
            // Whatever could not be saved has been undone.
            self.has_failed = false;
            return;
        }
        let is_saved = match file::read(&self.name) {
            Contents::Missing => file::write(&self.name, &text),
            Contents::Unreadable => false,
            Contents::Bytes(bytes) => {
                let bytes = bytes.as_slice();
                if bytes == text.as_bytes() {
                    true
                } else if self.is_on_disk && bytes == self.saved_text.as_bytes() {
                    file::write(&self.name, &text)
                } else {
                    self.leave_to_the_other_session();
                    return;
                }
            }
        };
        if is_saved {
            self.saved_text = text;
            self.is_on_disk = true;
            self.has_saved = true;
            self.has_failed = false;
        } else {
            self.has_failed = true;
            if !self.has_warned {
                self.has_warned = true;
                ui::message(&format!("Could not save to {}.", self.name));
            }
        }
    }

    /// The file holds what this session did not put there. Saving would lose it.
    fn leave_to_the_other_session(&mut self) {
        self.has_failed = true;
        if !self.has_told_of_change {
            self.has_told_of_change = true;
            ui::message(&format!(
                "{} was changed by another session. It stays as it is, and your changes are not saved.",
                self.name
            ));
        }
    }

    fn say_what_is_saved(&mut self) {
        if self.has_failed {
            ui::message("Your changes are not saved.");
        } else if self.has_saved {
            ui::message(&format!("Your changes are saved in {}.", self.name));
        }
    }
}

// =================================================================== Writing

fn add_line(out: &mut String, kind: &str, fields: &[String]) {
    out.push_str(kind);
    for field in fields {
        out.push('\t');
        out.push_str(field);
    }
    out.push('\n');
}

/// A text field.
fn escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(c),
        }
    }
    out
}

fn yes_or_no(value: bool) -> String {
    if value {
        "yes".to_string()
    } else {
        "no".to_string()
    }
}

fn date_or_missing(date: Option<LocalDate>) -> String {
    match date {
        Some(date) => date.to_string(),
        None => MISSING.to_string(),
    }
}

fn person_fields(p: &Registrant) -> Vec<String> {
    vec![
        escape(&p.name),
        escape(&p.email),
        escape(&p.chosen_programme),
        p.registration_date.to_string(),
        escape(&p.gender),
        double_to_string(p.high_school_result),
        double_to_string(p.registration_fee),
        yes_or_no(p.regis_fee_status),
        p.regis_fee_due_date.to_string(),
    ]
}

fn enrolment_fields(enrolment: &R<StudentCourseAssociation>) -> Vec<String> {
    let e = enrolment.borrow();
    vec![
        escape(&e.student_id),
        escape(&e.course_code),
        escape(&e.course_type),
        double_to_string(e.price),
        e.register_date.to_string(),
        date_or_missing(e.removed_date),
    ]
}

fn student_ids(list: &DList<R<Student>>) -> Vec<String> {
    let mut ids = Vec::new();
    for student in list.iter() {
        ids.push(escape(&student.borrow().student_id));
    }
    ids
}

fn group_ids(list: &DList<R<TutorialGroup>>) -> Vec<String> {
    let mut ids = Vec::new();
    for group in list.iter() {
        ids.push(escape(&group.borrow().group_id));
    }
    ids
}

/// What is found, in order, each ID once.
struct Found<T> {
    items: Vec<T>,
    ids: HashSet<String>,
}

impl<T> Found<T> {
    fn new() -> Self {
        Self {
            items: Vec::new(),
            ids: HashSet::new(),
        }
    }

    fn add(&mut self, id: String, item: T) {
        if self.ids.insert(id) {
            self.items.push(item);
        }
    }
}

fn add_group(found: &mut Found<R<TutorialGroup>>, group: R<TutorialGroup>) {
    let id = group.borrow().group_id.clone();
    found.add(id, group);
}

fn add_student(found: &mut Found<R<Student>>, student: R<Student>) {
    let id = student.borrow().student_id.clone();
    found.add(id, student);
}

/// The programmes of all faculties. The university's own list is behind while
/// the faculty menus are open.
fn all_programmes(university: &University) -> Vec<R<Programme>> {
    let mut found = Vec::new();
    for faculty in university.faculty_list.iter() {
        for programme in faculty.borrow().programme_list.iter() {
            found.push(programme);
        }
    }
    found
}

/// Every group in the data, once.
fn all_groups(university: &University) -> Vec<R<TutorialGroup>> {
    let mut found = Found::new();
    for group in university.tutorial_group_list.iter() {
        add_group(&mut found, group);
    }
    for programme in all_programmes(university) {
        for group in programme.borrow().tutorial_group_list.iter() {
            add_group(&mut found, group);
        }
    }
    found.items
}

/// Every student in the data, once.
fn all_students(university: &University, groups: &[R<TutorialGroup>]) -> Vec<R<Student>> {
    let mut found = Found::new();
    for list in [
        &university.student_list,
        &university.black_list,
        &university.removed_list,
        &university.waiting_list_history,
    ] {
        for student in list.iter() {
            add_student(&mut found, student);
        }
    }
    for group in groups {
        let g = group.borrow();
        if let Some(student) = &g.group_rep {
            add_student(&mut found, student.clone());
        }
        for student in g.enrolled_students.iter() {
            add_student(&mut found, student);
        }
    }
    for programme in all_programmes(university) {
        for student in programme.borrow().waiting_list_queue.iter() {
            add_student(&mut found, student);
        }
    }
    found.items
}

/// The text of the file.
pub fn make_text(university: &University) -> String {
    let groups = all_groups(university);
    let mut out = String::new();
    add_line(&mut out, "university", &[VERSION.to_string()]);
    let (student, tutor, group) = counters();
    add_line(
        &mut out,
        "counters",
        &[student.to_string(), tutor.to_string(), group.to_string()],
    );
    let is_open = *university.regis_status.borrow();
    let status = if is_open { "open" } else { "closed" };
    add_line(&mut out, "registration", &[status.to_string()]);
    add_people(&mut out, university, &groups);
    add_groups(&mut out, university, &groups);
    for faculty in university.faculty_list.iter() {
        add_faculty(&mut out, &faculty);
    }
    add_assignments(&mut out, university);
    add_line(&mut out, "end", &[]);
    out
}

fn add_people(out: &mut String, university: &University, groups: &[R<TutorialGroup>]) {
    for registrant in university.registrant_queue.iter() {
        add_line(out, "registrant", &person_fields(&registrant.borrow()));
    }
    for registrant in university.rejected_list.iter() {
        add_line(out, "rejected", &person_fields(&registrant.borrow()));
    }
    for student in all_students(university, groups) {
        let s = student.borrow();
        let mut fields = vec![escape(&s.student_id)];
        fields.extend(person_fields(&s.reg));
        fields.push(s.admission_date.to_string());
        fields.push(double_to_string(s.tuition_fee));
        fields.push(yes_or_no(s.tuition_fee_status));
        fields.push(date_or_missing(s.tuition_fee_due_date));
        add_line(out, "student", &fields);
    }
    add_line(out, "students", &student_ids(&university.student_list));
    add_line(out, "blacklist", &student_ids(&university.black_list));
    add_line(out, "removed", &student_ids(&university.removed_list));
    let waited = student_ids(&university.waiting_list_history);
    add_line(out, "waited", &waited);
}

fn add_groups(out: &mut String, university: &University, groups: &[R<TutorialGroup>]) {
    for group in groups {
        let g = group.borrow();
        let representative = match &g.group_rep {
            Some(student) => escape(&student.borrow().student_id),
            None => MISSING.to_string(),
        };
        let mut fields = vec![
            escape(&g.group_id),
            g.capacity.to_string(),
            representative,
            escape(&g.programme_id),
        ];
        fields.extend(student_ids(&g.enrolled_students));
        add_line(out, "group", &fields);
    }
    add_line(out, "groups", &group_ids(&university.tutorial_group_list));
}

fn add_faculty(out: &mut String, faculty: &R<Faculty>) {
    let f = faculty.borrow();
    let fields = [escape(&f.faculty_id), escape(&f.faculty_name)];
    add_line(out, "faculty", &fields);
    for course in f.course_list.iter() {
        let c = course.borrow();
        let fields = [
            escape(&c.course_code),
            escape(&c.course_name),
            escape(&c.course_type),
            double_to_string(c.price),
            c.credit_hour.to_string(),
        ];
        add_line(out, "course", &fields);
    }
    for material in f.course_material_list.iter() {
        add_line(out, "material", &[escape(&material)]);
    }
    for programme in f.programme_list.iter() {
        let p = programme.borrow();
        let fields = [escape(&p.programme_id), escape(&p.programme_name)];
        add_line(out, "programme", &fields);
        add_line(out, "programme-groups", &group_ids(&p.tutorial_group_list));
        let mut waiting = Vec::new();
        for student in p.waiting_list_queue.iter() {
            waiting.push(escape(&student.borrow().student_id));
        }
        add_line(out, "waiting", &waiting);
    }
    for association in f.programme_course_list.iter() {
        let a = association.borrow();
        let fields = [
            escape(&a.programme_id),
            escape(&a.course_code),
            escape(&a.course_type),
        ];
        add_line(out, "link", &fields);
    }
}

fn add_assignments(out: &mut String, university: &University) {
    for enrolment in university.student_course_list.iter() {
        add_line(out, "enrolment", &enrolment_fields(&enrolment));
    }
    for enrolment in university.student_course_history.iter() {
        add_line(out, "past-enrolment", &enrolment_fields(&enrolment));
    }
    for tutor in university.tutor_list.iter() {
        let t = tutor.borrow();
        let fields = [
            escape(&t.tutor_id),
            escape(&t.tutor_name),
            t.tutor_age.to_string(),
            escape(&t.gender),
            escape(&t.education_level),
        ];
        add_line(out, "tutor", &fields);
    }
    for association in university.tutor_course_list.iter() {
        let a = association.borrow();
        let fields = [
            escape(&a.tutor_id),
            escape(&a.course_code),
            escape(&a.tutor_type),
        ];
        add_line(out, "tutor-course", &fields);
    }
    for association in university.tutorial_grp_course_list.iter() {
        let a = association.borrow();
        let tutor_id = match &a.tutor_id {
            Some(tutor_id) => escape(tutor_id),
            None => MISSING.to_string(),
        };
        let fields = [escape(&a.group_id), escape(&a.course_code), tutor_id];
        add_line(out, "group-course", &fields);
    }
    for association in university.tutorial_grps_tutor_list.iter() {
        let a = association.borrow();
        let fields = [escape(&a.group_id), escape(&a.tutor_id)];
        add_line(out, "group-tutor", &fields);
    }
}

// =================================================================== Reading

/// Java's `new String(bytes, UTF_8)`.
fn lossy(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// The data in a file, or the number of its first damaged line.
pub fn load(bytes: &[u8]) -> Result<University, usize> {
    let mut reader = Reader::new(&lossy(bytes));
    let Some(university) = read_all(&mut reader) else {
        return Err(reader.taken);
    };
    // Nothing in the file may get lost: writing it again has to give the same.
    match first_difference(bytes, make_text(&university).as_bytes()) {
        Some(line) => Err(line),
        None => Ok(university),
    }
}

/// The number of the first line that differs.
fn first_difference(a: &[u8], b: &[u8]) -> Option<usize> {
    if a == b {
        return None;
    }
    let a: Vec<&[u8]> = a.split(|byte| *byte == b'\n').collect();
    let b: Vec<&[u8]> = b.split(|byte| *byte == b'\n').collect();
    let mut i = 0;
    while i < a.len() && i < b.len() && a[i] == b[i] {
        i += 1;
    }
    Some(i + 1)
}

/// Whether a counter that stands at `last` has given out this ID. `id_of`
/// makes the ID of a number, which starts with `letter`.
fn was_given_out(id: &str, letter: char, last: i32, id_of: fn(i32) -> String) -> bool {
    let Some(digits) = id.strip_prefix(letter) else {
        return false;
    };
    match parse_int(digits) {
        Ok(number) => number >= 1 && number <= last && id_of(number) == id,
        Err(_) => false,
    }
}

/// The students or groups that the file has defined so far, by ID.
type ById<T> = HashMap<String, R<T>>;

fn has_tutor(tutors: &DList<R<Tutor>>, id: &str) -> bool {
    for tutor in tutors.iter() {
        if tutor.borrow().tutor_id == id {
            return true;
        }
    }
    false
}

/// Takes a file apart, line by line and field by field. A method that gives
/// `None` has found the line taken last to be damaged.
struct Reader {
    lines: Vec<String>,
    /// How many lines are taken, so also the number of the last one.
    taken: usize,
    /// The fields of that line, and which comes next.
    fields: Vec<String>,
    next_field: usize,
}

impl Reader {
    fn new(text: &str) -> Self {
        Self {
            lines: text.split('\n').map(|line| line.to_string()).collect(),
            taken: 0,
            fields: Vec::new(),
            next_field: 0,
        }
    }

    /// Whether a line of this kind comes next.
    fn is_next(&self, kind: &str) -> bool {
        match self.lines.get(self.taken) {
            Some(line) => line.split('\t').next() == Some(kind),
            None => false,
        }
    }

    /// Takes a line of this kind, with any number of fields.
    fn take_any(&mut self, kind: &str) -> Option<()> {
        let is_right = self.is_next(kind);
        let line = self.lines.get(self.taken).cloned();
        self.taken += 1;
        if !is_right {
            return None;
        }
        self.fields = line?.split('\t').map(|field| field.to_string()).collect();
        self.next_field = 1;
        Some(())
    }

    /// Takes a line of this kind, with `count` fields after the first.
    fn take(&mut self, kind: &str, count: usize) -> Option<()> {
        self.take_any(kind)?;
        if self.fields.len() == count + 1 {
            Some(())
        } else {
            None
        }
    }

    fn has_field(&self) -> bool {
        self.next_field < self.fields.len()
    }

    /// The next field as it stands in the file.
    fn raw(&mut self) -> Option<String> {
        let field = self.fields.get(self.next_field)?.clone();
        self.next_field += 1;
        Some(field)
    }

    fn text(&mut self) -> Option<String> {
        let field = self.raw()?;
        let mut out = String::new();
        let mut is_escaped = false;
        for c in field.chars() {
            if is_escaped {
                match c {
                    '\\' => out.push('\\'),
                    't' => out.push('\t'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    _ => return None,
                }
                is_escaped = false;
            } else if c == '\\' {
                is_escaped = true;
            } else {
                out.push(c);
            }
        }
        if is_escaped {
            None
        } else {
            Some(out)
        }
    }

    /// Whether the next field stands for `null`. If so, it is taken.
    fn is_missing(&mut self) -> bool {
        let is_missing = match self.fields.get(self.next_field) {
            Some(field) => field == MISSING,
            None => false,
        };
        if is_missing {
            self.next_field += 1;
        }
        is_missing
    }

    fn int(&mut self) -> Option<i32> {
        parse_int(&self.raw()?).ok()
    }

    /// The last number that a counter gave out.
    fn counter(&mut self) -> Option<i32> {
        let number = self.int()?;
        if number >= 0 {
            Some(number)
        } else {
            None
        }
    }

    fn double(&mut self) -> Option<f64> {
        parse_double(&self.raw()?).ok()
    }

    /// One of two words: whether it is the first.
    fn either(&mut self, yes: &str, no: &str) -> Option<bool> {
        let field = self.raw()?;
        if field == yes {
            Some(true)
        } else if field == no {
            Some(false)
        } else {
            None
        }
    }

    fn date(&mut self) -> Option<LocalDate> {
        LocalDate::parse_iso(&self.raw()?)
    }

    fn date_or_missing(&mut self) -> Option<Option<LocalDate>> {
        if self.is_missing() {
            Some(None)
        } else {
            Some(Some(self.date()?))
        }
    }

    fn text_or_missing(&mut self) -> Option<Option<String>> {
        if self.is_missing() {
            Some(None)
        } else {
            Some(Some(self.text()?))
        }
    }

    fn person(&mut self) -> Option<Registrant> {
        Some(Registrant {
            name: self.text()?,
            email: self.text()?,
            chosen_programme: self.text()?,
            registration_date: self.date()?,
            gender: self.text()?,
            high_school_result: self.double()?,
            registration_fee: self.double()?,
            regis_fee_status: self.either("yes", "no")?,
            regis_fee_due_date: self.date()?,
        })
    }

    fn enrolment(&mut self) -> Option<R<StudentCourseAssociation>> {
        Some(r(StudentCourseAssociation {
            student_id: self.text()?,
            course_code: self.text()?,
            course_type: self.text()?,
            price: self.double()?,
            register_date: self.date()?,
            removed_date: self.date_or_missing()?,
        }))
    }

    /// The students that the rest of the line names.
    fn students(&mut self, students: &ById<Student>) -> Option<DList<R<Student>>> {
        let named = DList::new();
        while self.has_field() {
            let id = self.text()?;
            named.add(students.get(&id)?.clone());
        }
        Some(named)
    }

    /// The groups that the rest of the line names.
    fn groups(&mut self, groups: &ById<TutorialGroup>) -> Option<DList<R<TutorialGroup>>> {
        let named = DList::new();
        while self.has_field() {
            let id = self.text()?;
            named.add(groups.get(&id)?.clone());
        }
        Some(named)
    }
}

/// The lines up to `end`. What stands after that is left to the comparison.
fn read_all(reader: &mut Reader) -> Option<University> {
    let mut university = University::new();
    reader.take("university", 1)?;
    if reader.raw()? != VERSION {
        return None;
    }
    reader.take("counters", 3)?;
    let last_student = reader.counter()?;
    let last_tutor = reader.counter()?;
    let last_group = reader.counter()?;
    reader.take("registration", 1)?;
    university.regis_status = r(reader.either("open", "closed")?);

    let students = read_people(reader, &mut university, last_student)?;
    let groups = read_groups(reader, &mut university, last_group, &students)?;
    for _ in 0..FACULTIES {
        let faculty = read_faculty(reader, &students, &groups)?;
        university.faculty_list.add(faculty);
    }
    university.refresh_combined_lists();
    read_assignments(reader, &university, last_tutor)?;
    reader.take("end", 0)?;

    set_counters(last_student, last_tutor, last_group);
    Some(university)
}

/// Gives every student that the file defines.
fn read_people(
    reader: &mut Reader,
    university: &mut University,
    last_student: i32,
) -> Option<ById<Student>> {
    while reader.is_next("registrant") {
        reader.take("registrant", PERSON)?;
        university.registrant_queue.enqueue(r(reader.person()?));
    }
    while reader.is_next("rejected") {
        reader.take("rejected", PERSON)?;
        university.rejected_list.add(r(reader.person()?));
    }
    let mut students = HashMap::new();
    while reader.is_next("student") {
        reader.take("student", PERSON + 5)?;
        let id = reader.text()?;
        if !was_given_out(&id, 'S', last_student, student_id_of) || students.contains_key(&id) {
            return None;
        }
        let student = Student {
            student_id: id.clone(),
            reg: reader.person()?,
            admission_date: reader.date()?,
            tuition_fee: reader.double()?,
            tuition_fee_status: reader.either("yes", "no")?,
            tuition_fee_due_date: reader.date_or_missing()?,
        };
        students.insert(id, r(student));
    }
    reader.take_any("students")?;
    university.student_list = reader.students(&students)?;
    reader.take_any("blacklist")?;
    university.black_list = reader.students(&students)?;
    reader.take_any("removed")?;
    university.removed_list = reader.students(&students)?;
    reader.take_any("waited")?;
    university.waiting_list_history = reader.students(&students)?;
    Some(students)
}

/// Gives every group that the file defines.
fn read_groups(
    reader: &mut Reader,
    university: &mut University,
    last_group: i32,
    students: &ById<Student>,
) -> Option<ById<TutorialGroup>> {
    let mut groups = HashMap::new();
    while reader.is_next("group") {
        reader.take_any("group")?;
        let id = reader.text()?;
        if !was_given_out(&id, 'G', last_group, group_id_of) || groups.contains_key(&id) {
            return None;
        }
        let capacity = reader.int()?;
        let group_rep = match reader.text_or_missing()? {
            Some(rep_id) => Some(students.get(&rep_id)?.clone()),
            None => None,
        };
        let group = TutorialGroup {
            group_id: id.clone(),
            capacity,
            group_rep,
            programme_id: reader.text()?,
            enrolled_students: reader.students(students)?,
        };
        groups.insert(id, r(group));
    }
    reader.take_any("groups")?;
    university.tutorial_group_list = reader.groups(&groups)?;
    Some(groups)
}

fn read_faculty(
    reader: &mut Reader,
    students: &ById<Student>,
    groups: &ById<TutorialGroup>,
) -> Option<R<Faculty>> {
    reader.take("faculty", 2)?;
    let mut faculty = Faculty {
        faculty_id: reader.text()?,
        faculty_name: reader.text()?,
        course_list: DList::new(),
        course_material_list: DList::new(),
        programme_list: DList::new(),
        programme_course_list: DList::new(),
    };
    while reader.is_next("course") {
        reader.take("course", 5)?;
        faculty.course_list.add(r(Course {
            course_code: reader.text()?,
            course_name: reader.text()?,
            course_type: reader.text()?,
            price: reader.double()?,
            credit_hour: reader.int()?,
        }));
    }
    while reader.is_next("material") {
        reader.take("material", 1)?;
        faculty.course_material_list.add(reader.text()?);
    }
    faculty.programme_list = read_programmes(reader, students, groups)?;
    while reader.is_next("link") {
        reader.take("link", 3)?;
        faculty
            .programme_course_list
            .add(r(ProgrammeCourseAssociation {
                programme_id: reader.text()?,
                course_code: reader.text()?,
                course_type: reader.text()?,
            }));
    }
    Some(r(faculty))
}

fn read_programmes(
    reader: &mut Reader,
    students: &ById<Student>,
    groups: &ById<TutorialGroup>,
) -> Option<DList<R<Programme>>> {
    let programmes = DList::new();
    while reader.is_next("programme") {
        reader.take("programme", 2)?;
        let programme_id = reader.text()?;
        let programme_name = reader.text()?;
        reader.take_any("programme-groups")?;
        let tutorial_group_list = reader.groups(groups)?;
        reader.take_any("waiting")?;
        let waiting_list_queue = Queue::new();
        for student in reader.students(students)?.iter() {
            waiting_list_queue.enqueue(student);
        }
        programmes.add(r(Programme {
            programme_id,
            programme_name,
            tutorial_group_list,
            waiting_list_queue,
        }));
    }
    Some(programmes)
}

fn read_assignments(reader: &mut Reader, university: &University, last_tutor: i32) -> Option<()> {
    while reader.is_next("enrolment") {
        reader.take("enrolment", 6)?;
        university.student_course_list.add(reader.enrolment()?);
    }
    while reader.is_next("past-enrolment") {
        reader.take("past-enrolment", 6)?;
        university.student_course_history.add(reader.enrolment()?);
    }
    while reader.is_next("tutor") {
        reader.take("tutor", 5)?;
        let tutor_id = reader.text()?;
        if !was_given_out(&tutor_id, 'T', last_tutor, tutor_id_of)
            || has_tutor(&university.tutor_list, &tutor_id)
        {
            return None;
        }
        university.tutor_list.add(r(Tutor {
            tutor_id,
            tutor_name: reader.text()?,
            tutor_age: reader.int()?,
            gender: reader.text()?,
            education_level: reader.text()?,
        }));
    }
    while reader.is_next("tutor-course") {
        reader.take("tutor-course", 3)?;
        university.tutor_course_list.add(r(TutorCourseAssociation {
            tutor_id: reader.text()?,
            course_code: reader.text()?,
            tutor_type: reader.text()?,
        }));
    }
    while reader.is_next("group-course") {
        reader.take("group-course", 3)?;
        university
            .tutorial_grp_course_list
            .add(r(TutorialGrpCourseAssociation {
                group_id: reader.text()?,
                course_code: reader.text()?,
                tutor_id: reader.text_or_missing()?,
            }));
    }
    while reader.is_next("group-tutor") {
        reader.take("group-tutor", 2)?;
        university
            .tutorial_grps_tutor_list
            .add(r(TutorTutorialGrpAssociation {
                group_id: reader.text()?,
                tutor_id: reader.text()?,
            }));
    }
    Some(())
}
