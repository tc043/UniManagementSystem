package control;

import adt.DoublyLinkedList;
import adt.LinkedQueue;
import entity.Course;
import entity.Faculty;
import entity.Programme;
import entity.Registrant;
import entity.Student;
import entity.StudentCourseAssociation;
import entity.TutorCourseAssociation;
import entity.TutorialGroup;
import entity.TutorialGrpCourseAssociation;
import entity.University;

/**
 * Everything outside the faculties that stores a programme ID or a course code,
 * or that depends on a programme. The records here must follow a change to one.
 */
public class CodeReferences {

    private final LinkedQueue<Registrant> registrantQueue;
    private final DoublyLinkedList<Registrant> rejectedList;
    private final DoublyLinkedList<Student> studentList;
    private final DoublyLinkedList<Student> blackList;
    private final DoublyLinkedList<Student> removedList;
    private final DoublyLinkedList<TutorialGroup> tutorialGroupList;
    private final DoublyLinkedList<StudentCourseAssociation> studentCourseList;
    private final DoublyLinkedList<StudentCourseAssociation> studentCourseHistory;
    private final DoublyLinkedList<TutorCourseAssociation> tutorCourseList;
    private final DoublyLinkedList<TutorialGrpCourseAssociation> tutorialGrpCourseList;
    private final DoublyLinkedList<Student> waitingListHistory;
    private final DoublyLinkedList<Faculty> facultyList;

    public CodeReferences(University university) {
        this.registrantQueue = university.getRegistrantQueue();
        this.rejectedList = university.getRejectedList();
        this.studentList = university.getStudentList();
        this.blackList = university.getBlackList();
        this.removedList = university.getRemovedList();
        this.tutorialGroupList = university.getTutorialGroupList();
        this.studentCourseList = university.getStudentCourseList();
        this.studentCourseHistory = university.getStudentCourseHistory();
        this.tutorCourseList = university.getTutorCourseList();
        this.tutorialGrpCourseList = university.getTutorialGrpCourseList();
        this.waitingListHistory = university.getWaitingListHistory();
        this.facultyList = university.getFacultyList();
    }

    /** Whether a faculty other than this one has a course with this code. */
    public boolean isCourseElsewhere(Faculty faculty, String courseCode) {
        for (Faculty other : facultyList) {
            if (other != faculty && hasCourse(other, courseCode)) {
                return true;
            }
        }
        return false;
    }

    private static boolean hasCourse(Faculty faculty, String courseCode) {
        for (Course course : faculty.getCourseList()) {
            if (course.getCourseCode().equals(courseCode)) {
                return true;
            }
        }
        return false;
    }

    private static boolean hasProgramme(Faculty faculty, String programmeId) {
        for (Programme programme : faculty.getProgrammeList()) {
            if (programme.getProgrammeId().equals(programmeId)) {
                return true;
            }
        }
        return false;
    }

    /** Who and what belongs to a programme, or null if there is nothing. It has to stay then. */
    public String whatProgrammeHas(String programmeId) {
        int students = 0;
        for (Student student : studentList) {
            students += student.getChosenProgramme().equals(programmeId) ? 1 : 0;
        }
        for (Student student : blackList) {
            students += student.getChosenProgramme().equals(programmeId) ? 1 : 0;
        }
        int registrants = 0;
        for (Registrant registrant : registrantQueue) {
            registrants += registrant.getChosenProgramme().equals(programmeId) ? 1 : 0;
        }
        int groups = 0;
        for (TutorialGroup group : tutorialGroupList) {
            groups += group.getProgrammeId().equals(programmeId) ? 1 : 0;
        }
        if (students + registrants + groups == 0) {
            return null;
        }
        return students + " student(s), " + registrants + " registrant(s) and " + groups + " tutorial group(s)";
    }

    /** How many students on the roll and on the blacklist take a course of this faculty. */
    public int countStudents(Faculty faculty, String courseCode) {
        int count = 0;
        for (Student student : DoublyLinkedList.combine(studentList, blackList)) {
            if (takes(student, courseCode) && !takesElsewhere(student, faculty, courseCode)) {
                count++;
            }
        }
        return count;
    }

    private boolean takes(Student student, String courseCode) {
        for (StudentCourseAssociation e : studentCourseList) {
            if (e.getCourseCode().equals(courseCode) && e.getStudentId().equals(student.getStudentId())) {
                return true;
            }
        }
        return false;
    }

    /** In an older data file both faculties may use a code. It means the course of the student's own faculty. */
    private boolean takesElsewhere(Student student, Faculty faculty, String courseCode) {
        for (Faculty other : facultyList) {
            if (other != faculty && hasCourse(other, courseCode) && hasProgramme(other, student.getChosenProgramme())) {
                return true;
            }
        }
        return false;
    }

    /** How many times a course is assigned to a tutor or a tutorial group. */
    public int countAssignments(String courseCode) {
        int count = 0;
        for (TutorCourseAssociation e : tutorCourseList) {
            count += e.getCourseCode().equals(courseCode) ? 1 : 0;
        }
        for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
            count += e.getCourseCode().equals(courseCode) ? 1 : 0;
        }
        return count;
    }

    public void removeAssignments(String courseCode) {
        for (TutorCourseAssociation e : tutorCourseList) {
            if (e.getCourseCode().equals(courseCode)) {
                tutorCourseList.remove(tutorCourseList.positionOf(e));
            }
        }
        for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
            if (e.getCourseCode().equals(courseCode)) {
                tutorialGrpCourseList.remove(tutorialGrpCourseList.positionOf(e));
            }
        }
    }

    /** The rows of the tutorial groups of a programme that have a course. */
    public DoublyLinkedList<TutorialGrpCourseAssociation> groupsWithCourse(String programmeId, String courseCode) {
        DoublyLinkedList<TutorialGrpCourseAssociation> rows = new DoublyLinkedList<>();
        for (TutorialGroup group : tutorialGroupList) {
            if (!group.getProgrammeId().equals(programmeId)) {
                continue;
            }
            for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
                if (e.getGroupId().equals(group.getGroupId()) && e.getCourseCode().equals(courseCode)) {
                    rows.add(e);
                }
            }
        }
        return rows;
    }

    public void removeFromGroups(DoublyLinkedList<TutorialGrpCourseAssociation> rows) {
        for (TutorialGrpCourseAssociation e : rows) {
            tutorialGrpCourseList.remove(tutorialGrpCourseList.positionOf(e));
        }
    }

    public void renameProgramme(String oldId, String newId) {
        for (Registrant registrant : registrantQueue) {
            renameProgramme(registrant, oldId, newId);
        }
        for (Registrant registrant : rejectedList) {
            renameProgramme(registrant, oldId, newId);
        }
        for (Student student : studentList) {
            renameProgramme(student, oldId, newId);
        }
        for (Student student : blackList) {
            renameProgramme(student, oldId, newId);
        }
        for (Student student : removedList) {
            renameProgramme(student, oldId, newId);
        }
        for (TutorialGroup group : tutorialGroupList) {
            if (group.getProgrammeId().equals(oldId)) {
                group.setProgrammeId(newId);
            }
        }
    }

    private static void renameProgramme(Registrant registrant, String oldId, String newId) {
        if (registrant.getChosenProgramme().equals(oldId)) {
            registrant.setChosenProgram(newId);
        }
    }

    /** Before a programme is removed: the students in its queue can be queued again. */
    public void clearQueue(Programme programme) {
        while (!programme.getWaitingListQueue().isEmpty()) {
            waitingListHistory.remove(
                    waitingListHistory.positionOf(programme.getWaitingListQueue().dequeue()));
        }
    }

    public void renameCourse(String oldCode, String newCode) {
        for (StudentCourseAssociation e : studentCourseList) {
            if (e.getCourseCode().equals(oldCode)) {
                e.setCourseCode(newCode);
            }
        }
        for (StudentCourseAssociation e : studentCourseHistory) {
            if (e.getCourseCode().equals(oldCode)) {
                e.setCourseCode(newCode);
            }
        }
        for (TutorCourseAssociation e : tutorCourseList) {
            if (e.getCourseCode().equals(oldCode)) {
                e.setCourseCode(newCode);
            }
        }
        for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
            if (e.getCourseCode().equals(oldCode)) {
                e.setCourseCode(newCode);
            }
        }
    }
}
