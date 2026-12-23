package dao;

import adt.DoublyLinkedList;
import entity.Course;
import entity.Faculty;
import entity.Programme;
import entity.ProgrammeCourseAssociation;
import entity.Registrant;
import entity.Student;
import entity.StudentCourseAssociation;
import entity.Tutor;
import entity.TutorCourseAssociation;
import entity.TutorTutorialGrpAssociation;
import entity.TutorialGroup;
import entity.TutorialGrpCourseAssociation;
import entity.University;
import java.time.LocalDate;

/**
 * Makes the text of the data file. A line is a kind and its fields, with a tab
 * between them. DataReader reads the same lines in the same order.
 */
final class DataWriter {

    private final StringBuilder text = new StringBuilder();

    private DataWriter() {
    }

    static String write(University university) {
        DataWriter writer = new DataWriter();
        writer.university(university);
        return writer.text.toString();
    }

    private void university(University university) {
        start("university");
        plain("1");
        end();
        start("counters");
        number(Student.getLastNumber());
        number(Tutor.getLastNumber());
        number(TutorialGroup.getLastNumber());
        end();
        start("registration");
        plain(university.getRegisStatus() ? "open" : "closed");
        end();

        for (Registrant registrant : university.getRegistrantQueue()) {
            start("registrant");
            person(registrant);
            end();
        }
        for (Registrant registrant : university.getRejectedList()) {
            start("rejected");
            person(registrant);
            end();
        }

        DoublyLinkedList<TutorialGroup> groups = allGroups(university);
        for (Student student : allStudents(university, groups)) {
            student(student);
        }
        students("students", university.getStudentList());
        students("blacklist", university.getBlackList());
        students("removed", university.getRemovedList());
        students("waited", university.getWaitingListHistory());
        for (TutorialGroup group : groups) {
            group(group);
        }
        groups("groups", university.getTutorialGroupList());

        for (Faculty faculty : university.getFacultyList()) {
            faculty(faculty);
        }

        for (StudentCourseAssociation enrolment : university.getStudentCourseList()) {
            enrolment("enrolment", enrolment);
        }
        for (StudentCourseAssociation enrolment : university.getStudentCourseHistory()) {
            enrolment("past-enrolment", enrolment);
        }

        for (Tutor tutor : university.getTutorList()) {
            start("tutor");
            words(tutor.getTutorId());
            words(tutor.getTutorName());
            number(tutor.getTutorAge());
            words(tutor.getGender());
            words(tutor.getEducationLevel());
            end();
        }
        for (TutorCourseAssociation association : university.getTutorCourseList()) {
            start("tutor-course");
            words(association.getTutorId());
            words(association.getCourseCode());
            words(association.getTutorType());
            end();
        }
        for (TutorialGrpCourseAssociation association : university.getTutorialGrpCourseList()) {
            start("group-course");
            words(association.getGroupId());
            words(association.getCourseCode());
            words(association.getTutorid());
            end();
        }
        for (TutorTutorialGrpAssociation association : university.getTutorialGrpsTutorList()) {
            start("group-tutor");
            words(association.getGroupId());
            words(association.getTutorId());
            end();
        }
        start("end");
        end();
    }

    /** Every group once: the university's list, then any only a programme has. */
    private static DoublyLinkedList<TutorialGroup> allGroups(University university) {
        DoublyLinkedList<TutorialGroup> groups = new DoublyLinkedList<>();
        addNew(groups, university.getTutorialGroupList());
        for (Faculty faculty : university.getFacultyList()) {
            for (Programme programme : faculty.getProgrammeList()) {
                addNew(groups, programme.getTutorialGroupList());
            }
        }
        return groups;
    }

    /** Every student the data can reach, once. */
    private static DoublyLinkedList<Student> allStudents(University university, DoublyLinkedList<TutorialGroup> groups) {
        DoublyLinkedList<Student> students = new DoublyLinkedList<>();
        addNew(students, university.getStudentList());
        addNew(students, university.getBlackList());
        addNew(students, university.getRemovedList());
        addNew(students, university.getWaitingListHistory());
        for (TutorialGroup group : groups) {
            if (group.getGroupRep() != null && !students.contains(group.getGroupRep())) {
                students.add(group.getGroupRep());
            }
            addNew(students, group.getEnrolledStudents());
        }
        for (Faculty faculty : university.getFacultyList()) {
            for (Programme programme : faculty.getProgrammeList()) {
                addNew(students, programme.getWaitingListQueue());
            }
        }
        return students;
    }

    private static <T> void addNew(DoublyLinkedList<T> list, Iterable<T> more) {
        for (T element : more) {
            if (!list.contains(element)) {
                list.add(element);
            }
        }
    }

    private void person(Registrant person) {
        words(person.getName());
        words(person.getEmail());
        words(person.getChosenProgramme());
        date(person.getRegistrationDate());
        words(person.getGender());
        number(person.getHighSchoolResult());
        number(person.getRegistrationFee());
        yesNo(person.getRegisFeeStatus());
        date(person.getRegisFeeDueDate());
    }

    private void student(Student student) {
        start("student");
        words(student.getStudentId());
        person(student);
        date(student.getAdmissionDate());
        number(student.getTuitionFee());
        yesNo(student.getTuitionFeeStatus());
        date(student.getTuitionFeeDueDate());
        end();
    }

    private void students(String kind, Iterable<Student> students) {
        start(kind);
        for (Student student : students) {
            words(student.getStudentId());
        }
        end();
    }

    private void group(TutorialGroup group) {
        start("group");
        words(group.getGroupId());
        number(group.getCapacity());
        words(group.getGroupRep() == null ? null : group.getGroupRep().getStudentId());
        words(group.getProgrammeId());
        for (Student student : group.getEnrolledStudents()) {
            words(student.getStudentId());
        }
        end();
    }

    private void groups(String kind, Iterable<TutorialGroup> groups) {
        start(kind);
        for (TutorialGroup group : groups) {
            words(group.getGroupId());
        }
        end();
    }

    private void faculty(Faculty faculty) {
        start("faculty");
        words(faculty.getFacultyID());
        words(faculty.getFacultyName());
        end();
        for (Course course : faculty.getCourseList()) {
            start("course");
            words(course.getCourseCode());
            words(course.getCourseName());
            words(course.getCourseType());
            number(course.getPrice());
            number(course.getCreditHour());
            end();
        }
        for (String material : faculty.getCourseMaterialList()) {
            start("material");
            words(material);
            end();
        }
        for (Programme programme : faculty.getProgrammeList()) {
            start("programme");
            words(programme.getProgrammeId());
            words(programme.getProgrammeName());
            end();
            groups("programme-groups", programme.getTutorialGroupList());
            students("waiting", programme.getWaitingListQueue());
        }
        for (ProgrammeCourseAssociation association : faculty.getProgrammeCourseList()) {
            start("link");
            words(association.getProgrammeId());
            words(association.getCourseCode());
            words(association.getCourseType());
            end();
        }
    }

    private void enrolment(String kind, StudentCourseAssociation enrolment) {
        start(kind);
        words(enrolment.getStudentId());
        words(enrolment.getCourseCode());
        words(enrolment.getCourseType());
        number(enrolment.getPrice());
        date(enrolment.getRegisterDate());
        date(enrolment.getRemovedDate());
        end();
    }

    private void start(String kind) {
        text.append(kind);
    }

    private void end() {
        text.append('\n');
    }

    private void plain(String field) {
        text.append('\t').append(field);
    }

    /** A text field. Backslash, tab and line ends are escaped; null is \-. */
    private void words(String field) {
        if (field == null) {
            plain("\\-");
            return;
        }
        plain(field.replace("\\", "\\\\").replace("\t", "\\t").replace("\n", "\\n").replace("\r", "\\r"));
    }

    private void number(int field) {
        plain(Integer.toString(field));
    }

    private void number(double field) {
        plain(Double.toString(field));
    }

    private void yesNo(boolean field) {
        plain(field ? "yes" : "no");
    }

    private void date(LocalDate field) {
        plain(field == null ? "\\-" : field.toString());
    }
}
