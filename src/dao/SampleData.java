package dao;

import adt.DoublyLinkedList;
import adt.LinkedQueue;
import entity.Registrant;
import entity.Student;
import entity.TutorialGroup;
import entity.University;

/** The data the program starts with when there is no data file. */
final class SampleData {

    private SampleData() {
    }

    static University create() {
        University university = new University();

        // Student registration
        LinkedQueue<Registrant> registrants = new RegistrantInitializer().initializeRegistrant();
        addAll(new StudentInitializer().initializeStudent(registrants), university.getStudentList());
        while (!registrants.isEmpty()) {
            university.getRegistrantQueue().enqueue(registrants.dequeue());
        }
        addAll(new StudentCourseInitializer().initializeStudentCourse(), university.getStudentCourseList());

        // Programmes and courses
        addAll(new FacultyInitializer().initializeFaculty(), university.getFacultyList());
        university.refreshCombinedLists();

        // Tutorial groups
        addAll(new TutGroupInitializer().initializeTutGroup(university.getProgrammeList(), university.getStudentList()),
                university.getTutorialGroupList());
        // The seeded group members are placed already, so they cannot be queued again.
        for (TutorialGroup group : university.getTutorialGroupList()) {
            for (Student student : group.getEnrolledStudents()) {
                university.getWaitingListHistory().add(student);
            }
        }

        // Teaching assignment
        addAll(new TutorInitializer().initializeTutor(), university.getTutorList());
        addAll(new TutorCourseInitializer().initializeTutorCourse(), university.getTutorCourseList());
        addAll(new TutGrpCourseInitializer().initializeTutGrpCourse(), university.getTutorialGrpCourseList());
        addAll(new TutorTutGroupInitializer().initializeTutorTutGroup(), university.getTutorialGrpsTutorList());

        return university;
    }

    private static <T> void addAll(DoublyLinkedList<T> from, DoublyLinkedList<T> to) {
        for (T element : from) {
            to.add(element);
        }
    }
}
