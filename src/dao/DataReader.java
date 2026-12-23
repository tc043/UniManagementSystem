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
import java.nio.charset.StandardCharsets;
import java.time.LocalDate;
import utility.Dates;

/**
 * Reads what DataWriter writes. Anything else in the file is damage, and the
 * first damaged line is reported.
 */
final class DataReader {

    static final class DamagedException extends Exception {

        final int line;

        DamagedException(int line) {
            this.line = line;
        }
    }

    // The menu of the course subsystem is made for these.
    private static final int NUMBER_OF_FACULTIES = 2;

    private final String[] lines;
    private int lineNumber = 0;
    private String[] fields;
    private int fieldsRead;
    private final University university = new University();
    // All that have been defined so far, so that one ID is always one object.
    private final DoublyLinkedList<Student> students = new DoublyLinkedList<>();
    private final DoublyLinkedList<TutorialGroup> groups = new DoublyLinkedList<>();

    private DataReader(String[] lines) {
        this.lines = lines;
    }

    static University read(byte[] file) throws DamagedException {
        String text = new String(file, StandardCharsets.UTF_8);
        University university = new DataReader(text.split("\n", -1)).university();
        checkSame(file, DataWriter.write(university).getBytes(StandardCharsets.UTF_8));
        return university;
    }

    /**
     * What was read must give the same file again, byte for byte. If it does
     * not, something in the file would get lost.
     */
    private static void checkSame(byte[] file, byte[] again) throws DamagedException {
        // In this charset every byte is one character.
        String[] fileLines = new String(file, StandardCharsets.ISO_8859_1).split("\n", -1);
        String[] againLines = new String(again, StandardCharsets.ISO_8859_1).split("\n", -1);
        for (int i = 0; i < Math.max(fileLines.length, againLines.length); i++) {
            if (i >= fileLines.length || i >= againLines.length || !fileLines[i].equals(againLines[i])) {
                throw new DamagedException(i + 1);
            }
        }
    }

    private University university() throws DamagedException {
        expect("university", 1);
        if (!plain().equals("1")) {
            throw damaged();
        }
        expect("counters", 3);
        Student.setLastNumber(counter());
        Tutor.setLastNumber(counter());
        TutorialGroup.setLastNumber(counter());
        expect("registration", 1);
        university.setRegisStatus(either("open", "closed"));

        while (isNext("registrant")) {
            expect("registrant", 9);
            university.getRegistrantQueue().enqueue(person());
        }
        while (isNext("rejected")) {
            expect("rejected", 9);
            university.getRejectedList().add(person());
        }

        while (isNext("student")) {
            student();
        }
        expect("students");
        students(university.getStudentList());
        expect("blacklist");
        students(university.getBlackList());
        expect("removed");
        students(university.getRemovedList());
        expect("waited");
        students(university.getWaitingListHistory());
        while (isNext("group")) {
            group();
        }
        expect("groups");
        groups(university.getTutorialGroupList());

        for (int i = 0; i < NUMBER_OF_FACULTIES; i++) {
            faculty();
        }
        university.refreshCombinedLists();

        while (isNext("enrolment")) {
            expect("enrolment", 6);
            university.getStudentCourseList().add(enrolment());
        }
        while (isNext("past-enrolment")) {
            expect("past-enrolment", 6);
            university.getStudentCourseHistory().add(enrolment());
        }

        while (isNext("tutor")) {
            tutor();
        }
        while (isNext("tutor-course")) {
            expect("tutor-course", 3);
            university.getTutorCourseList().add(new TutorCourseAssociation(words(), words(), words()));
        }
        while (isNext("group-course")) {
            expect("group-course", 3);
            university.getTutorialGrpCourseList().add(
                    new TutorialGrpCourseAssociation(words(), words(), wordsOrNull()));
        }
        while (isNext("group-tutor")) {
            expect("group-tutor", 2);
            university.getTutorialGrpsTutorList().add(new TutorTutorialGrpAssociation(words(), words()));
        }
        expect("end", 0);
        return university;
    }

    private Registrant person() throws DamagedException {
        return new Registrant(words(), words(), words(), date(), words(), decimal(), decimal(),
                either("yes", "no"), date());
    }

    private void student() throws DamagedException {
        expect("student", 14);
        String id = givenId("S%06d", Student.getLastNumber());
        if (findStudent(id) != null) {
            throw damaged();
        }
        students.add(new Student(id, person(), date(), decimal(), either("yes", "no"), dateOrNull()));
    }

    /** The rest of the line: the IDs of students that have been defined. */
    private void students(DoublyLinkedList<Student> list) throws DamagedException {
        while (hasMoreFields()) {
            list.add(knownStudent(words()));
        }
    }

    private void group() throws DamagedException {
        expect("group");
        String id = givenId("G%04d", TutorialGroup.getLastNumber());
        if (findGroup(id) != null) {
            throw damaged();
        }
        int capacity = integer();
        String representative = wordsOrNull();
        TutorialGroup group = new TutorialGroup(id, words());
        group.setCapacity(capacity);
        if (representative != null) {
            group.setGroupRep(knownStudent(representative));
        }
        students(group.getEnrolledStudents());
        groups.add(group);
    }

    /** The rest of the line: the IDs of groups that have been defined. */
    private void groups(DoublyLinkedList<TutorialGroup> list) throws DamagedException {
        while (hasMoreFields()) {
            TutorialGroup group = findGroup(words());
            if (group == null) {
                throw damaged();
            }
            list.add(group);
        }
    }

    private void faculty() throws DamagedException {
        expect("faculty", 2);
        Faculty faculty = new Faculty(words(), words());
        university.getFacultyList().add(faculty);
        while (isNext("course")) {
            expect("course", 5);
            faculty.getCourseList().add(new Course(words(), words(), words(), decimal(), integer()));
        }
        while (isNext("material")) {
            expect("material", 1);
            faculty.getCourseMaterialList().add(words());
        }
        while (isNext("programme")) {
            expect("programme", 2);
            Programme programme = new Programme(words(), words());
            faculty.getProgrammeList().add(programme);
            expect("programme-groups");
            groups(programme.getTutorialGroupList());
            expect("waiting");
            while (hasMoreFields()) {
                programme.getWaitingListQueue().enqueue(knownStudent(words()));
            }
        }
        while (isNext("link")) {
            expect("link", 3);
            faculty.getProgrammeCourseList().add(new ProgrammeCourseAssociation(words(), words(), words()));
        }
    }

    private StudentCourseAssociation enrolment() throws DamagedException {
        return new StudentCourseAssociation(words(), words(), words(), decimal(), date(), dateOrNull());
    }

    private void tutor() throws DamagedException {
        expect("tutor", 5);
        String id = givenId("T%04d", Tutor.getLastNumber());
        for (Tutor other : university.getTutorList()) {
            if (other.getTutorId().equals(id)) {
                throw damaged();
            }
        }
        university.getTutorList().add(new Tutor(id, words(), integer(), words(), words()));
    }

    private Student findStudent(String id) {
        for (Student student : students) {
            if (student.getStudentId().equals(id)) {
                return student;
            }
        }
        return null;
    }

    private Student knownStudent(String id) throws DamagedException {
        Student student = findStudent(id);
        if (student == null) {
            throw damaged();
        }
        return student;
    }

    private TutorialGroup findGroup(String id) {
        for (TutorialGroup group : groups) {
            if (group.getGroupId().equals(id)) {
                return group;
            }
        }
        return null;
    }

    /** The current line is damaged. */
    private DamagedException damaged() {
        return new DamagedException(lineNumber);
    }

    private boolean isNext(String kind) {
        return lineNumber < lines.length && lines[lineNumber].split("\t", -1)[0].equals(kind);
    }

    /** Goes to the next line, which must be of this kind. */
    private void expect(String kind) throws DamagedException {
        boolean right = isNext(kind);
        lineNumber++;
        if (!right) {
            throw damaged();
        }
        fields = lines[lineNumber - 1].split("\t", -1);
        fieldsRead = 1;
    }

    /** The same, for a line with a fixed number of fields after the kind. */
    private void expect(String kind, int numberOfFields) throws DamagedException {
        expect(kind);
        if (fields.length != numberOfFields + 1) {
            throw damaged();
        }
    }

    private boolean hasMoreFields() {
        return fieldsRead < fields.length;
    }

    /** The next field as it stands in the file. */
    private String plain() throws DamagedException {
        if (!hasMoreFields()) {
            throw damaged();
        }
        return fields[fieldsRead++];
    }

    /** The next field with its escapes undone. */
    private String words() throws DamagedException {
        String field = plain();
        StringBuilder result = new StringBuilder();
        for (int i = 0; i < field.length(); i++) {
            char c = field.charAt(i);
            if (c != '\\') {
                result.append(c);
                continue;
            }
            i++;
            switch (i < field.length() ? field.charAt(i) : ' ') {
                case '\\' ->
                    result.append('\\');
                case 't' ->
                    result.append('\t');
                case 'n' ->
                    result.append('\n');
                case 'r' ->
                    result.append('\r');
                default ->
                    throw damaged();
            }
        }
        return result.toString();
    }

    /** True if the next field is \-, which stands for null. It is skipped then. */
    private boolean isNull() {
        if (hasMoreFields() && fields[fieldsRead].equals("\\-")) {
            fieldsRead++;
            return true;
        }
        return false;
    }

    private String wordsOrNull() throws DamagedException {
        return isNull() ? null : words();
    }

    private int integer() throws DamagedException {
        try {
            return Integer.parseInt(plain());
        } catch (NumberFormatException e) {
            throw damaged();
        }
    }

    private double decimal() throws DamagedException {
        try {
            return Double.parseDouble(plain());
        } catch (NumberFormatException e) {
            throw damaged();
        }
    }

    private LocalDate date() throws DamagedException {
        LocalDate date = Dates.parse(plain());
        if (date == null) {
            throw damaged();
        }
        return date;
    }

    private LocalDate dateOrNull() throws DamagedException {
        return isNull() ? null : date();
    }

    /** One of two words: true for the first. */
    private boolean either(String yes, String no) throws DamagedException {
        String field = plain();
        if (!field.equals(yes) && !field.equals(no)) {
            throw damaged();
        }
        return field.equals(yes);
    }

    private int counter() throws DamagedException {
        int last = integer();
        if (last < 0) {
            throw damaged();
        }
        return last;
    }

    /**
     * An ID that its counter has given out: a letter and a number from 1 to
     * last. Any other could be given out a second time later.
     */
    private String givenId(String format, int last) throws DamagedException {
        String id = words();
        int number;
        try {
            number = id.isEmpty() ? 0 : Integer.parseInt(id.substring(1));
        } catch (NumberFormatException e) {
            throw damaged();
        }
        if (number < 1 || number > last || !id.equals(String.format(format, number))) {
            throw damaged();
        }
        return id;
    }
}
