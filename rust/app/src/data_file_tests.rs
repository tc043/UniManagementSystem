//! Tests of `data_file`. They stand apart because the Rattle port has the
//! same `data_file` without them.

use crate::dao::initialize_university;
use crate::data_file::{load, make_text};
use crate::entity::{r, Registrant, Student, TutorialGrpCourseAssociation};
use crate::java::LocalDate;

/// Text with everything in it that has to be escaped, or looks like it.
const ODD: &str = "\\ \t \n \r \\- \\t \u{0} é 學 \u{1F600} \u{FFFD}";

/// A file with every kind of line in it, and a value in every field.
fn good() -> String {
    let mut u = initialize_university();
    u.regis_status = r(false);
    for name in [ODD, "\\-", "", "Ann"] {
        let day = LocalDate::dmy(29, 2, 2024);
        let registrant = Registrant::new(name, "a@b.co", "RDS", day, "F", 0.1 + 0.2, true);
        u.rejected_list.add(r(registrant.clone()));
        u.registrant_queue.enqueue(r(registrant.clone()));
        let student = Student::from_registrant(&registrant);
        student.borrow_mut().tuition_fee = 1e23;
        student.borrow_mut().tuition_fee_due_date = Some(LocalDate::dmy(1, 1, 1));
        u.student_list.add(student);
    }
    for list in [&u.black_list, &u.removed_list] {
        for _ in 0..2 {
            if let Some(student) = u.student_list.remove(3) {
                list.add(student);
            }
        }
    }
    let programme = u.programme_list.get(0).unwrap();
    for i in [5, 0, 4] {
        let student = u.student_list.get(i).unwrap();
        programme.borrow().waiting_list_queue.enqueue(student);
    }
    let group = u.tutorial_group_list.get(0).unwrap();
    group.borrow_mut().group_rep = u.student_list.get(1);
    u.tutorial_group_list.remove(2);
    let faculty = u.faculty_list.get(1).unwrap();
    for material in [ODD, "BAET1111:Notes"] {
        let list = faculty.borrow().course_material_list.clone();
        list.add(material.to_string());
    }
    let enrolment = u.student_course_list.remove(0).unwrap();
    enrolment.borrow_mut().removed_date = Some(LocalDate::dmy(31, 12, 2025));
    u.student_course_history.add(enrolment);
    u.tutorial_grp_course_list
        .add(TutorialGrpCourseAssociation::new(
            "G0001",
            "BACS2222",
            Some("T0002"),
        ));
    make_text(&u)
}

/// What a file gives: its own text again, or its first damaged line.
fn outcome(bytes: &[u8]) -> Result<Vec<u8>, usize> {
    load(bytes).map(|university| make_text(&university).into_bytes())
}

fn assert_loads(text: &str) {
    assert_eq!(outcome(text.as_bytes()), Ok(text.as_bytes().to_vec()));
}

/// The number of the first line that starts with `start`.
fn number_of(text: &str, start: &str) -> usize {
    let found = text.split('\n').position(|line| line.starts_with(start));
    found.unwrap_or_else(|| panic!("no line starts with {start:?}")) + 1
}

/// The text with other lines in place of line `number`.
fn replaced(text: &str, number: usize, new: &[&str]) -> String {
    let mut lines: Vec<&str> = text.split('\n').collect();
    lines.splice(number - 1..number, new.iter().copied());
    lines.join("\n")
}

/// The text with `value` in one field of line `number`.
fn with_field(text: &str, number: usize, field: usize, value: &str) -> String {
    let line = text.split('\n').nth(number - 1).unwrap();
    let mut fields: Vec<&str> = line.split('\t').collect();
    fields[field] = value;
    replaced(text, number, &[&fields.join("\t")])
}

#[test]
fn what_is_loaded_is_what_was_saved() {
    assert_loads(&make_text(&initialize_university()));
    let good = good();
    for kind in [
        "registrant",
        "rejected",
        "student",
        "group",
        "material",
        "past-enrolment",
    ] {
        number_of(&good, &format!("{kind}\t"));
    }
    assert_loads(&good);
}

#[test]
fn a_loaded_object_is_the_same_one_everywhere() {
    let u = load(good().as_bytes()).unwrap_or_else(|line| panic!("line {line} is damaged"));
    let student = u.student_list.get(1).unwrap();
    student.borrow_mut().reg.name = "Changed".to_string();
    let group = u.tutorial_group_list.get(0).unwrap();
    group.borrow_mut().capacity = 7;
    let programme = u.programme_list.get(0).unwrap();
    let same = programme.borrow().tutorial_group_list.get(0).unwrap();
    assert_eq!(same.borrow().capacity, 7);
    let member = group.borrow().enrolled_students.get(1).unwrap();
    assert_eq!(member.borrow().reg.name, "Changed");
    let representative = group.borrow().group_rep.clone().unwrap();
    assert_eq!(representative.borrow().reg.name, "Changed");
    // And the next ID follows the last one.
    let registrant = u.registrant_queue.peek().unwrap();
    let next = Student::from_registrant(&registrant.borrow());
    assert_eq!(next.borrow().student_id, "S000017");
}

#[test]
fn a_bad_field_damages_its_line() {
    let good = good();
    let cases: [(&str, usize, &[&str]); 26] = [
        ("university", 1, &["2", "01", "", "1.0"]),
        ("counters", 1, &["x", "", "-1", "2147483648", "15", "1"]),
        ("counters", 2, &["-1", "5"]),
        ("counters", 3, &["-1", "3"]),
        ("registration", 1, &["", "Open", "yes"]),
        ("registrant", 1, &["\\x", "a\\", "\\-", "\\\\\\"]),
        (
            "registrant",
            4,
            &[
                "",
                "\\-",
                "2024-2-29",
                "2023-02-29",
                "2024-13-01",
                "2024-00-10",
                "2024-01-00",
                "24-01-01",
                "02024-01-01",
                "+024-01-01",
                "2024/01/01",
                "2024-01-01 ",
                "２０２４-01-01",
            ],
        ),
        ("rejected", 6, &["", "x", "\\-", "3,5"]),
        ("rejected", 8, &["", "Yes", "true", "\\-"]),
        ("student\t", 1, &["", "\\-", "S1", "S000000", "S000017"]),
        ("student\t", 1, &["S0000001", "s000001", "S+00001", "G0001"]),
        ("student\t", 1, &["S000002\\t", "S-00001", "学"]),
        ("student\t", 14, &["", "\\\\-", "never"]),
        ("students\t", 1, &["", "\\-", "S000099", "G0001"]),
        ("blacklist\t", 1, &["", "S000099"]),
        ("removed\t", 2, &["", "S000099"]),
        ("waited\t", 1, &["", "S000099"]),
        ("group\t", 1, &["", "G1", "G0005", "G0000", "S000001"]),
        ("group\t", 2, &["", "\\-", "24.0", "x"]),
        ("group\t", 3, &["", "S000099", "\\\\-"]),
        ("group\t", 5, &["", "S000099", "\\-"]),
        ("groups\t", 1, &["", "G0005", "\\-"]),
        ("programme-groups\t", 1, &["", "G0005", "\\-"]),
        ("waiting\t", 1, &["", "S000099", "\\-"]),
        ("tutor\t", 1, &["", "\\-", "T1", "T0000", "T0007"]),
        ("tutor\t", 3, &["", "x", "30.0", "\\-"]),
    ];
    for (start, field, values) in cases {
        for value in values {
            let number = number_of(&good, start);
            let text = with_field(&good, number, field, value);
            // A counter that is too low damages the first line with a higher number.
            let expected = match (start, field, *value) {
                ("counters", 1, "15" | "1") => {
                    let last = value.parse::<i32>().unwrap_or(0);
                    let mut lines = text.split('\n');
                    let is_high = |line: &str| {
                        let id = line.strip_prefix("student\tS").and_then(|l| l.get(..6));
                        id.is_some_and(|id| id.parse::<i32>().unwrap_or(0) > last)
                    };
                    lines.position(is_high).map_or(0, |i| i + 1)
                }
                ("counters", 2, "5") => number_of(&text, "tutor\tT0006"),
                ("counters", 3, "3") => number_of(&text, "group\tG0004"),
                _ => number,
            };
            let what = format!("{value:?} in field {field} of {start:?}");
            assert_eq!(outcome(text.as_bytes()), Err(expected), "{what}");
        }
    }
}

#[test]
fn a_wrong_number_of_fields_damages_the_line() {
    let good = good();
    let lines: Vec<&str> = good.split('\n').collect();
    // These hold any number of IDs, and one more ID or field is no ID.
    for (i, line) in lines.iter().enumerate().take(lines.len() - 1) {
        let longer = replaced(&good, i + 1, &[&format!("{line}\t")]);
        assert_eq!(outcome(longer.as_bytes()), Err(i + 1), "{line:?} and a tab");
        let is_list = [
            "students",
            "blacklist",
            "removed",
            "waited",
            "groups",
            "programme-groups",
            "waiting",
        ]
        .iter()
        .any(|kind| line.split('\t').next() == Some(kind));
        let is_group = line.starts_with("group\t") && line.split('\t').count() > 5;
        let shorter = line.rsplit_once('\t').map(|(rest, _)| rest);
        if let (Some(shorter), false) = (shorter, is_list || is_group) {
            let shorter = replaced(&good, i + 1, &[shorter]);
            assert_eq!(outcome(shorter.as_bytes()), Err(i + 1), "{line:?} cut");
        }
    }
}

#[test]
fn a_line_out_of_place_is_damaged() {
    let good = good();
    let lines: Vec<&str> = good.split('\n').collect();
    for (i, line) in lines.iter().enumerate().take(lines.len() - 1) {
        for wrong in ["", "x", "END", "\u{feff}end", "end\t"] {
            let text = replaced(&good, i + 1, &[wrong, line]);
            assert_eq!(
                outcome(text.as_bytes()),
                Err(i + 1),
                "{wrong:?} at {line:?}"
            );
        }
        // The rest is missing: with the line's own end, it is the empty line
        // that is wrong, and without it, the line after.
        let cut = lines[..=i].join("\n");
        assert_eq!(outcome(cut.as_bytes()), Err(i + 2), "cut after {line:?}");
        assert_eq!(outcome((cut + "\n").as_bytes()), {
            if line == &"end" {
                Ok(good.clone().into_bytes())
            } else {
                Err(i + 2)
            }
        });
    }
}

#[test]
fn an_id_is_defined_once() {
    let good = good();
    for start in ["student\tS000001", "group\tG0001", "tutor\tT0001"] {
        let number = number_of(&good, start);
        let line = good.split('\n').nth(number - 1).unwrap();
        let text = replaced(&good, number, &[line, line]);
        assert_eq!(outcome(text.as_bytes()), Err(number + 1), "{start:?} twice");
    }
}

#[test]
fn there_are_two_faculties() {
    let good = good();
    let first = number_of(&good, "faculty\t");
    let second = number_of(&good, "faculty\tFOET");
    let enrolment = number_of(&good, "enrolment\t");
    let lines: Vec<&str> = good.split('\n').collect();
    let one = [&lines[..second - 1], &lines[enrolment - 1..]].concat();
    assert_eq!(outcome(one.join("\n").as_bytes()), Err(second));
    let none = [&lines[..first - 1], &lines[enrolment - 1..]].concat();
    assert_eq!(outcome(none.join("\n").as_bytes()), Err(first));
    let third = replaced(&good, enrolment, &["faculty\tA\tB", lines[enrolment - 1]]);
    assert_eq!(outcome(third.as_bytes()), Err(enrolment));
}

/// These read well, but writing them again would change them.
#[test]
fn what_would_be_written_differently_is_damaged() {
    let good = good();
    for (start, field, value) in [
        ("counters", 1, "+16"),
        ("counters", 1, "016"),
        ("registrant", 1, "a\rb"),
        ("rejected", 6, "3"),
        ("rejected", 6, " 3.5 "),
        ("rejected", 6, "3.50"),
        ("rejected", 6, "3.5d"),
        ("course", 4, "1e3"),
        ("course", 5, "٣"),
        ("group\t", 2, "+24"),
        ("tutor\t", 3, "030"),
    ] {
        let number = number_of(&good, start);
        let text = with_field(&good, number, field, value);
        let what = format!("{value:?} in field {field} of {start:?}");
        assert_eq!(outcome(text.as_bytes()), Err(number), "{what}");
    }
    // A student that nothing names would be lost.
    let number = number_of(&good, "students\t");
    let text = replaced(&good, number, &["students"]);
    assert_eq!(
        outcome(text.as_bytes()),
        Err(number_of(&good, "student\t")),
        "no students"
    );
    // After the end, and at the end.
    let lines = good.split('\n').count();
    for (text, line) in [
        (format!("{good}x"), lines),
        (format!("{good}\n"), lines + 1),
        (format!("{good}university\t1\n"), lines),
        (good.trim_end().to_string(), lines),
        (good.replace('\n', "\r\n"), 1),
        (format!("\u{feff}{good}"), 1),
        (String::new(), 1),
        ("\n".to_string(), 1),
    ] {
        assert_eq!(outcome(text.as_bytes()), Err(line));
    }
    // A bad byte reads as U+FFFD, and would be written as that.
    let number = number_of(&good, "rejected\tAnn");
    let at = good.find("rejected\tAnn").unwrap() + "rejected\tAn".len();
    let mut bytes = good.clone().into_bytes();
    bytes[at] = 0xFF;
    assert_eq!(outcome(&bytes), Err(number));
    // A line that can't be read comes before one that would change.
    let last = number_of(&good, "group-tutor\t");
    let text = replaced(&good, last, &["group-tutor"]);
    let text = with_field(&text, number_of(&good, "counters"), 1, "+16");
    assert_eq!(outcome(text.as_bytes()), Err(last));
}

/// The same numbers for the same seed (SplitMix64).
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        usize::try_from((z ^ (z >> 31)) % n as u64).unwrap()
    }
}

/// Changes, drops, doubles or swaps some of `parts`.
fn mutate(random: &mut Random, parts: &mut Vec<Vec<u8>>, new: Vec<u8>) {
    let i = random.below(parts.len());
    let j = random.below(parts.len());
    match random.below(5) {
        0 => parts[i] = new,
        1 => drop(parts.remove(i)),
        2 => parts.insert(j, parts[i].clone()),
        3 => parts.swap(i, j),
        _ => {
            let bytes = &mut parts[i];
            if bytes.is_empty() {
                bytes.push(b'0');
            } else {
                let at = random.below(bytes.len());
                bytes[at] = u8::try_from(random.below(256)).unwrap();
            }
        }
    }
}

#[test]
fn a_file_loads_whole_or_not_at_all() {
    let good = good().into_bytes();
    let all: Vec<Vec<u8>> = good.split(|b| *b == b'\n').map(<[u8]>::to_vec).collect();
    let mut random = Random(1);
    let (mut loaded, mut refused) = (0, 0);
    for _ in 0..5000 {
        let mut lines = all.clone();
        for _ in 0..=random.below(3) {
            let other = all[random.below(all.len())].clone();
            if random.below(3) == 0 {
                mutate(&mut random, &mut lines, other);
                continue;
            }
            let other: Vec<&[u8]> = other.split(|b| *b == b'\t').collect();
            let other = other[random.below(other.len())].to_vec();
            if lines.is_empty() {
                continue;
            }
            let line = random.below(lines.len());
            let mut fields: Vec<Vec<u8>> = lines[line]
                .split(|b| *b == b'\t')
                .map(<[u8]>::to_vec)
                .collect();
            mutate(&mut random, &mut fields, other);
            lines[line] = fields.join(&b'\t');
        }
        let bytes = lines.join(&b'\n');
        match outcome(&bytes) {
            Ok(same) => {
                assert_eq!(same, bytes);
                loaded += 1;
            }
            Err(line) => {
                let pieces = bytes.split(|b| *b == b'\n').count();
                assert!((1..=pieces + 1).contains(&line), "line {line} of {pieces}");
                refused += 1;
            }
        }
    }
    // Else the test tries too little.
    assert!(loaded > 200 && refused > 2000, "{loaded}, {refused}");
}
