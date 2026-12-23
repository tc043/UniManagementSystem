package entity;

import adt.DoublyLinkedList;
import adt.LinkedQueue;

/**
 * All the data. The subsystems share this one object and its lists; the data
 * file holds what is in here and the last ID numbers.
 */
public class University {

    // Student registration
    private boolean regisStatus = true;
    private final LinkedQueue<Registrant> registrantQueue = new LinkedQueue<>();
    private final DoublyLinkedList<Registrant> rejectedList = new DoublyLinkedList<>();
    private final DoublyLinkedList<Student> studentList = new DoublyLinkedList<>();
    private final DoublyLinkedList<Student> blackList = new DoublyLinkedList<>();
    private final DoublyLinkedList<Student> removedList = new DoublyLinkedList<>();
    private final DoublyLinkedList<StudentCourseAssociation> studentCourseList = new DoublyLinkedList<>();
    private final DoublyLinkedList<StudentCourseAssociation> studentCourseHistory = new DoublyLinkedList<>();

    // Programmes and courses
    private final DoublyLinkedList<Faculty> facultyList = new DoublyLinkedList<>();
    private final DoublyLinkedList<Course> courseList = new DoublyLinkedList<>();
    private final DoublyLinkedList<Programme> programmeList = new DoublyLinkedList<>();
    private final DoublyLinkedList<ProgrammeCourseAssociation> programmeCourseList = new DoublyLinkedList<>();

    // Tutorial groups
    private final DoublyLinkedList<TutorialGroup> tutorialGroupList = new DoublyLinkedList<>();
    private final DoublyLinkedList<Student> waitingListHistory = new DoublyLinkedList<>();

    // Teaching assignment
    private final DoublyLinkedList<Tutor> tutorList = new DoublyLinkedList<>();
    private final DoublyLinkedList<TutorCourseAssociation> tutorCourseList = new DoublyLinkedList<>();
    private final DoublyLinkedList<TutorialGrpCourseAssociation> tutorialGrpCourseList = new DoublyLinkedList<>();
    private final DoublyLinkedList<TutorTutorialGrpAssociation> tutorialGrpsTutorList = new DoublyLinkedList<>();

    /**
     * Rebuilds the university-wide course, programme and link lists from the
     * faculties. The subsystems hold on to these very lists, so they are
     * refilled in place.
     */
    public void refreshCombinedLists() {
        courseList.clear();
        programmeList.clear();
        programmeCourseList.clear();
        for (Faculty faculty : facultyList) {
            for (Course course : faculty.getCourseList()) {
                courseList.add(course);
            }
            for (Programme programme : faculty.getProgrammeList()) {
                programmeList.add(programme);
            }
            for (ProgrammeCourseAssociation association : faculty.getProgrammeCourseList()) {
                programmeCourseList.add(association);
            }
        }
    }

    /** True while registration is open. */
    public boolean getRegisStatus() {
        return regisStatus;
    }

    public void setRegisStatus(boolean regisStatus) {
        this.regisStatus = regisStatus;
    }

    public LinkedQueue<Registrant> getRegistrantQueue() {
        return registrantQueue;
    }

    public DoublyLinkedList<Registrant> getRejectedList() {
        return rejectedList;
    }

    public DoublyLinkedList<Student> getStudentList() {
        return studentList;
    }

    public DoublyLinkedList<Student> getBlackList() {
        return blackList;
    }

    public DoublyLinkedList<Student> getRemovedList() {
        return removedList;
    }

    public DoublyLinkedList<StudentCourseAssociation> getStudentCourseList() {
        return studentCourseList;
    }

    public DoublyLinkedList<StudentCourseAssociation> getStudentCourseHistory() {
        return studentCourseHistory;
    }

    public DoublyLinkedList<Faculty> getFacultyList() {
        return facultyList;
    }

    public DoublyLinkedList<Course> getCourseList() {
        return courseList;
    }

    public DoublyLinkedList<Programme> getProgrammeList() {
        return programmeList;
    }

    public DoublyLinkedList<ProgrammeCourseAssociation> getProgrammeCourseList() {
        return programmeCourseList;
    }

    public DoublyLinkedList<TutorialGroup> getTutorialGroupList() {
        return tutorialGroupList;
    }

    /** Every student who is queued for a tutorial group or placed in one. */
    public DoublyLinkedList<Student> getWaitingListHistory() {
        return waitingListHistory;
    }

    public DoublyLinkedList<Tutor> getTutorList() {
        return tutorList;
    }

    public DoublyLinkedList<TutorCourseAssociation> getTutorCourseList() {
        return tutorCourseList;
    }

    public DoublyLinkedList<TutorialGrpCourseAssociation> getTutorialGrpCourseList() {
        return tutorialGrpCourseList;
    }

    public DoublyLinkedList<TutorTutorialGrpAssociation> getTutorialGrpsTutorList() {
        return tutorialGrpsTutorList;
    }
}
