//! The original `dao` package: the hard-coded sample data.

use crate::entity::r;
use crate::entity::{
    Course, Faculty, Programme, ProgrammeCourseAssociation, Registrant, Student,
    StudentCourseAssociation, Tutor, TutorCourseAssociation, TutorTutorialGrpAssociation,
    TutorialGroup, TutorialGrpCourseAssociation, R,
};
use crate::java::{npe, DList, LocalDate, Queue};
use crate::university::University;

/// `SampleData.create()`: all of it.
pub fn initialize_university() -> University {
    let mut university = University::new();
    university.registrant_queue = initialize_registrant();
    university.student_list = initialize_student(&university.registrant_queue);
    university.student_course_list = initialize_student_course();
    university.faculty_list = initialize_faculty();
    university.refresh_combined_lists();
    university.tutorial_group_list =
        initialize_tut_group(&university.programme_list, &university.student_list);
    // The group members are placed already, so they cannot be queued again.
    for group in university.tutorial_group_list.iter() {
        for student in group.borrow().enrolled_students.iter() {
            university.waiting_list_history.add(student);
        }
    }
    university.tutor_list = initialize_tutor();
    university.tutor_course_list = initialize_tutor_course();
    university.tutorial_grp_course_list = initialize_tut_grp_course();
    university.tutorial_grps_tutor_list = initialize_tutor_tut_group();
    university
}

/// `FacultyInitializer.initializeFaculty()`.
fn initialize_faculty() -> DList<R<Faculty>> {
    let faculty_list = DList::new();
    let f1 = Faculty::new("FOCS", "FACULTY OF COMPUTING AND INFORMATION TECHNOLOGY");
    let f2 = Faculty::new("FOET", "FACULTY OF ENGINEERING AND TECHNOLOGY");
    faculty_list.add(f1.clone());
    faculty_list.add(f2.clone());
    {
        let f1 = f1.borrow();
        let f2 = f2.borrow();
        f1.programme_list.add(Programme::new("RDS", "Data Science"));
        f1.programme_list
            .add(Programme::new("RSW", "Software Engineering"));
        f2.programme_list.add(Programme::new(
            "REE",
            "Electrical And Electronics Engineering",
        ));
        f2.programme_list
            .add(Programme::new("RME", "Mechanical Engineering"));
        let focs = [
            ("BACS1111", "DATA SCIENCE", "MAIN", 777.0, 3),
            ("BACS2222", "ARTIFICIAL INTELLIGENCE", "ELECTIVE", 777.0, 4),
            (
                "BACS3333",
                "STATISTICS FOR DATA SCIENCE",
                "REPEAT",
                777.0,
                3,
            ),
            ("BACS4444", "DATABASE MANAGEMENT", "MAIN", 1080.0, 3),
            ("BACS5555", "CYBER SECURITY", "ELECTIVE", 777.0, 4),
            ("BACS6666", "NATURAL LANGUAGE PROCESSING", "MAIN", 7777.0, 3),
        ];
        let foet = [
            ("BAET1111", "BASIC ELECTRONIC", "MAIN", 777.0, 3),
            ("BAET2222", "ELECTRIC CIRCUITS", "ELECTIVE", 1080.0, 4),
            ("BAET3333", "ENGINEERING MATHEMATICS", "MAIN", 777.0, 3),
            ("BAET4444", "DIGITAL LOGIC DESIGN", "MAIN", 888.0, 3),
            ("BAET5555", "MICROPROCESSOR SYSTEM", "REPEAT", 1080.0, 3),
            ("BAET6666", "ELECTRICAL TECHNOLOGY ", "ELECTIVE", 777.0, 3),
        ];
        for (code, name, kind, price, hours) in focs {
            f1.course_list
                .add(Course::new(code, name, kind, price, hours));
        }
        for (code, name, kind, price, hours) in foet {
            f2.course_list
                .add(Course::new(code, name, kind, price, hours));
        }
        let focs_pc = [
            ("RDS", "BACS1111", "MAIN"),
            ("RDS", "BACS2222", "ELECTIVE"),
            ("RDS", "BACS4444", "MAIN"),
            ("RSW", "BACS3333", "ELECTIVE"),
            ("RSW", "BACS5555", "REPEAT"),
            ("RSW", "BACS6666", "MAIN"),
        ];
        let foet_pc = [
            ("REE", "BAET1111", "MAIN"),
            ("REE", "BAET3333", "MAIN"),
            ("REE", "BAET5555", "REPEAT"),
            ("RME", "BAET2222", "ELECTIVE"),
            ("RME", "BAET4444", "MAIN"),
            ("RME", "BAET6666", "ELECTIVE"),
        ];
        for (p, c, t) in focs_pc {
            f1.programme_course_list
                .add(ProgrammeCourseAssociation::new(p, c, t));
        }
        for (p, c, t) in foet_pc {
            f2.programme_course_list
                .add(ProgrammeCourseAssociation::new(p, c, t));
        }
    }
    faculty_list
}

/// One seeded registrant: name, email, programme, (day, month) in 2024,
/// gender, CGPA, registration fee paid.
type RegistrantSeed = (
    &'static str,
    &'static str,
    &'static str,
    (u32, u32),
    &'static str,
    f64,
    bool,
);

/// `RegistrantInitializer.initializeRegistrant()`.
fn initialize_registrant() -> Queue<R<Registrant>> {
    let queue = Queue::new();
    let seed: [RegistrantSeed; 23] = [
        (
            "Emily Wong",
            "emilywong123@gmail.com",
            "RDS",
            (3, 3),
            "F",
            4.0,
            false,
        ),
        (
            "Chan Mun Kit",
            "chanmk1@example.com",
            "RDS",
            (3, 3),
            "M",
            3.7,
            true,
        ),
        (
            "Lim Jia Cheng",
            "limjc123@gmail.com",
            "REE",
            (3, 3),
            "M",
            3.7,
            true,
        ),
        (
            "Michael Tan",
            "michaeltan123@gmail.com",
            "RSW",
            (4, 3),
            "M",
            3.5,
            true,
        ),
        (
            "Lewis Milton",
            "michaeltan123@gmail.com",
            "RME",
            (4, 3),
            "M",
            3.5,
            true,
        ),
        (
            "Jason Lau Meng Fai",
            "jasonlau1@example.com",
            "RSW",
            (6, 3),
            "M",
            4.0,
            true,
        ),
        (
            "Kong Yu Han",
            "kongyh1@example.com",
            "RDS",
            (6, 3),
            "M",
            3.5,
            true,
        ),
        (
            "Wong Shi Lu",
            "johnlim123@gmail.com",
            "REE",
            (6, 3),
            "F",
            3.9,
            true,
        ),
        (
            "Tong Kah Seng",
            "tongks1@example.com",
            "RSW",
            (6, 3),
            "M",
            4.0,
            true,
        ),
        (
            "Johnny Pang",
            "johnnyp123@gmail.com",
            "REE",
            (6, 3),
            "M",
            3.5,
            true,
        ),
        (
            "Sarah Lee",
            "sarahlee123@gmail.com",
            "RDS",
            (6, 3),
            "F",
            3.9,
            false,
        ),
        (
            "David Lim",
            "davidlim123@gmail.com",
            "RSW",
            (7, 3),
            "M",
            3.27,
            false,
        ),
        (
            "Liew Jia Jia",
            "lindatan123@gmail.com",
            "RME",
            (8, 3),
            "F",
            3.6,
            true,
        ),
        (
            "Linda Tan",
            "lindatan123@gmail.com",
            "RDS",
            (8, 3),
            "F",
            3.6,
            true,
        ),
        (
            "Max Low",
            "maryng123@gmail.com",
            "RME",
            (9, 3),
            "M",
            4.0,
            true,
        ),
        (
            "Mary Ng",
            "maryng123@gmail.com",
            "RDS",
            (9, 3),
            "F",
            4.0,
            true,
        ),
        (
            "John Tay",
            "stevenchew123@gmail.com",
            "REE",
            (10, 3),
            "M",
            3.8,
            true,
        ),
        (
            "Steven Chew",
            "stevenchew123@gmail.com",
            "RSW",
            (10, 3),
            "M",
            3.8,
            true,
        ),
        (
            "Felicia Chin",
            "sarahlee123@gmail.com",
            "REE",
            (6, 3),
            "F",
            3.9,
            false,
        ),
        (
            "Alex Chong",
            "alexchong@example.com",
            "REE",
            (6, 3),
            "M",
            4.0,
            true,
        ),
        (
            "John Lim",
            "johnlim123@gmail.com",
            "RSW",
            (6, 3),
            "M",
            3.9,
            true,
        ),
        (
            "Johnny Pang",
            "johnnyp123@gmail.com",
            "REE",
            (6, 3),
            "M",
            3.5,
            true,
        ),
        (
            "Wong Kah Hui",
            "emilywong123@gmail.com",
            "RME",
            (3, 3),
            "F",
            4.0,
            false,
        ),
    ];
    for (name, email, programme, (day, month), gender, result, paid) in seed {
        queue.enqueue(r(Registrant::new(
            name,
            email,
            programme,
            LocalDate::dmy(day, month, 2024),
            gender,
            result,
            paid,
        )));
    }
    queue
}

/// `StudentInitializer.initializeStudent(queue)`.
fn initialize_student(queue: &Queue<R<Registrant>>) -> DList<R<Student>> {
    let list = DList::new();
    for _ in 0..12 {
        let Some(registrant) = queue.dequeue() else {
            npe("Cannot invoke \"entity.Registrant.getName()\" because \"registrant\" is null");
        };
        let registrant = registrant.borrow().clone();
        list.add(Student::from_registrant(&registrant));
    }
    let fees = [
        (2634.0, LocalDate::dmy(31, 3, 2024)),
        (2634.0, LocalDate::dmy(28, 4, 2024)),
        (1857.0, LocalDate::dmy(12, 5, 2024)),
        (1857.0, LocalDate::dmy(23, 5, 2024)),
    ];
    for (i, (fee, due)) in (0..).zip(fees) {
        if let Some(s) = list.get(i) {
            let mut s = s.borrow_mut();
            s.tuition_fee = fee;
            s.tuition_fee_status = false;
            s.tuition_fee_due_date = Some(due);
        }
    }
    list
}

/// `StudentCourseInitializer.initializeStudentCourse()`.
fn initialize_student_course() -> DList<R<StudentCourseAssociation>> {
    let list = DList::new();
    let seed = [
        ("S000001", "BACS1111", "main", 777.0),
        ("S000001", "BACS2222", "elective", 777.0),
        ("S000001", "BACS4444", "main", 1080.0),
        ("S000002", "BACS1111", "main", 777.0),
        ("S000002", "BACS2222", "elective", 777.0),
        ("S000002", "BACS4444", "main", 1080.0),
        ("S000003", "BACS4444", "main", 1080.0),
        ("S000003", "BACS5555", "elective", 777.0),
        ("S000004", "BACS4444", "main", 1080.0),
        ("S000004", "BACS5555", "elective", 777.0),
    ];
    for (s, c, t, p) in seed {
        list.add(StudentCourseAssociation::new(s, c, t, p));
    }
    list
}

/// `TutGroupInitializer.initializeTutGroup(programmeList, studentList)`.
fn initialize_tut_group(
    programme_list: &DList<R<Programme>>,
    student_list: &DList<R<Student>>,
) -> DList<R<TutorialGroup>> {
    let list = DList::new();
    let g1 = TutorialGroup::new("RDS");
    let g2 = TutorialGroup::new("RSW");
    let g3 = TutorialGroup::new("REE");
    let g4 = TutorialGroup::new("RME");
    for (group, index) in [(&g1, 0), (&g1, 1), (&g2, 2)] {
        if let Some(s) = student_list.get(index) {
            group.borrow().enrolled_students.add(s);
        }
    }
    for (i, group) in (0..).zip([&g1, &g2, &g3, &g4]) {
        if let Some(p) = programme_list.get(i) {
            p.borrow().tutorial_group_list.add(group.clone());
        }
    }
    for group in [g1, g2, g3, g4] {
        list.add(group);
    }
    list
}

/// `TutorInitializer.initializeTutor()`.
fn initialize_tutor() -> DList<R<Tutor>> {
    let list = DList::new();
    let seed = [
        ("CHAN WEI KIEN", 30, "M", "DEGREE"),
        ("CHONG WEI LE", 40, "M", "DEGREE"),
        ("KONG JIA XIN", 25, "M", "MASTER"),
        ("JEERY TAY KIEN MUN", 35, "F", "DOCTORATE"),
        ("YAP JIE YING", 30, "F", "DOCTORATE"),
        ("WONG JIA MEI", 50, "F", "MASTER"),
    ];
    for (name, age, gender, level) in seed {
        list.add(Tutor::new(name, age, gender, level));
    }
    list
}

/// `TutorCourseInitializer.initializeTutorCourse()`.
fn initialize_tutor_course() -> DList<R<TutorCourseAssociation>> {
    let list = DList::new();
    let seed = [
        ("T0001", "BACS1111", "TUTORIAL"),
        ("T0001", "BAET1111", "PRACTICAL"),
        ("T0001", "BAET4444", "LECTURE"),
        ("T0002", "BACS1111", "TUTORIAL"),
        ("T0002", "BAET2222", "PRACTICAL"),
        ("T0002", "BACS6666", "LECTURE"),
        ("T0003", "BAET4444", "PRACTICAL"),
        ("T0004", "BACS3333", "LECTURE"),
        ("T0004", "BAET1111", "PRACTICAL"),
        ("T0005", "BACS5555", "PRACTICAL"),
        ("T0005", "BACS5555", "LECTURE"),
        ("T0006", "BACS5555", "LECTURE"),
    ];
    for (t, c, k) in seed {
        list.add(TutorCourseAssociation::new(t, c, k));
    }
    list
}

/// `TutGrpCourseInitializer.initializeTutGrpCourse()`.
fn initialize_tut_grp_course() -> DList<R<TutorialGrpCourseAssociation>> {
    let list = DList::new();
    let seed = [
        ("G0001", "BACS1111"),
        ("G0001", "BAET4444"),
        ("G0002", "BACS3333"),
        ("G0002", "BAET4444"),
        ("G0003", "BACS6666"),
        ("G0003", "BAET6666"),
        ("G0004", "BACS2222"),
        ("G0004", "BAET4444"),
    ];
    for (g, c) in seed {
        list.add(TutorialGrpCourseAssociation::new(g, c, None));
    }
    list
}

/// `TutorTutGroupInitializer.initializeTutorTutGroup()`.
fn initialize_tutor_tut_group() -> DList<R<TutorTutorialGrpAssociation>> {
    let list = DList::new();
    for (g, t) in [
        ("G0001", "T0001"),
        ("G0002", "T0002"),
        ("G0003", "T0003"),
        ("G0005", "T0005"),
    ] {
        list.add(TutorTutorialGrpAssociation::new(g, t));
    }
    list
}
