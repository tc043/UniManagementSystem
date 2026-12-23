package entity;

import adt.DoublyLinkedList;
import adt.LinkedQueue;
import java.util.HashSet;
import java.util.Set;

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

    // Tutorial groups
    private final DoublyLinkedList<TutorialGroup> tutorialGroupList = new DoublyLinkedList<>();
    private final DoublyLinkedList<Student> waitingListHistory = new DoublyLinkedList<>();

    // Teaching assignment
    private final DoublyLinkedList<Tutor> tutorList = new DoublyLinkedList<>();
    private final DoublyLinkedList<TutorCourseAssociation> tutorCourseList = new DoublyLinkedList<>();
    private final DoublyLinkedList<TutorialGrpCourseAssociation> tutorialGrpCourseList = new DoublyLinkedList<>();
    private final DoublyLinkedList<TutorTutorialGrpAssociation> tutorialGrpsTutorList = new DoublyLinkedList<>();

    /**
     * Rebuilds the university-wide course and programme lists from the
     * faculties. The subsystems hold on to these very lists, so they are
     * refilled in place.
     */
    public void refreshCombinedLists() {
        courseList.clear();
        programmeList.clear();
        for (Faculty faculty : facultyList) {
            for (Course course : faculty.getCourseList()) {
                courseList.add(course);
            }
            for (Programme programme : faculty.getProgrammeList()) {
                programmeList.add(programme);
            }
        }
    }

    /**
     * Takes a student out of the tutorial group, also as its representative,
     * and out of the waiting list. Returns whether there was a place to lose.
     */
    public boolean leavePlaces(Student student) {
        boolean hadPlace = false;
        for (TutorialGroup group : tutorialGroupList) {
            DoublyLinkedList<Student> students = group.getEnrolledStudents();
            if (students.remove(students.positionOf(student)) != null) {
                hadPlace = true;
            }
            if (student.equals(group.getGroupRep())) {
                group.setGroupRep(null);
                hadPlace = true;
            }
        }
        for (Programme programme : programmeList) {
            LinkedQueue<Student> queue = programme.getWaitingListQueue();
            // Once around, without the student.
            for (int i = queue.size(); i > 0; i--) {
                Student first = queue.dequeue();
                if (first.equals(student)) {
                    hadPlace = true;
                } else {
                    queue.enqueue(first);
                }
            }
        }
        // Back on the roll, the student can be queued again.
        waitingListHistory.remove(waitingListHistory.positionOf(student));
        return hadPlace;
    }

    /**
     * Takes out everyone who is not on the roll. Only an older data file has
     * such students. Returns how many lost a place.
     */
    public int clearPlaces() {
        Set<Student> placed = inGroupOrQueue();
        for (TutorialGroup group : tutorialGroupList) {
            placed.add(group.getGroupRep());
        }

        int count = 0;
        for (Student student : DoublyLinkedList.combine(blackList, removedList)) {
            // To look for each one everywhere would take long.
            if (placed.contains(student) && leavePlaces(student)) {
                count++;
            }
        }
        return count;
    }

    /**
     * Keeps only those who are in a group or a queue in the waiting list
     * history. An older data file can have others, whom nobody could queue
     * again. Returns how many that were.
     */
    public int clearHistory() {
        Set<Student> placed = inGroupOrQueue();
        DoublyLinkedList<Student> kept = new DoublyLinkedList<>();
        for (Student student : waitingListHistory) {
            if (placed.contains(student)) {
                kept.add(student);
            }
        }
        int count = waitingListHistory.size() - kept.size();
        waitingListHistory.clear();
        kept.forEach(waitingListHistory::add);
        return count;
    }

    private Set<Student> inGroupOrQueue() {
        Set<Student> placed = new HashSet<>();
        for (TutorialGroup group : tutorialGroupList) {
            group.getEnrolledStudents().forEach(placed::add);
        }
        for (Programme programme : programmeList) {
            programme.getWaitingListQueue().forEach(placed::add);
        }
        return placed;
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
