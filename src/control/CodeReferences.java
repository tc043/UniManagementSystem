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
import java.util.HashSet;
import java.util.Set;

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

    /**
     * In an older data file both faculties may use a code. It then means the course of one's own faculty.
     * These are the programmes for which it is not the course of this faculty.
     */
    private Set<String> programmesElsewhere(Faculty faculty, String courseCode) {
        Set<String> ids = new HashSet<>();
        for (Faculty other : facultyList) {
            if (other != faculty && hasCourse(other, courseCode)) {
                for (Programme programme : other.getProgrammeList()) {
                    ids.add(programme.getProgrammeId());
                }
            }
        }
        return ids;
    }

    /** The IDs of the tutorial groups for which it is not the course of this faculty either. */
    private Set<String> groupsElsewhere(Faculty faculty, String courseCode) {
        Set<String> programmes = programmesElsewhere(faculty, courseCode);
        Set<String> ids = new HashSet<>();
        for (TutorialGroup group : tutorialGroupList) {
            if (programmes.contains(group.getProgrammeId())) {
                ids.add(group.getGroupId());
            }
        }
        return ids;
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
        Set<String> takers = new HashSet<>();
        for (StudentCourseAssociation e : studentCourseList) {
            if (e.getCourseCode().equals(courseCode)) {
                takers.add(e.getStudentId());
            }
        }
        Set<String> elsewhere = programmesElsewhere(faculty, courseCode);
        int count = 0;
        for (Student student : DoublyLinkedList.combine(studentList, blackList)) {
            if (takers.contains(student.getStudentId()) && !elsewhere.contains(student.getChosenProgramme())) {
                count++;
            }
        }
        return count;
    }

    /**
     * How many times a course is assigned to a tutor or a tutorial group. A tutor's row does not say which
     * faculty's course it means, so it does not count when another faculty has the code too.
     */
    public int countAssignments(Faculty faculty, String courseCode) {
        int count = 0;
        if (!isCourseElsewhere(faculty, courseCode)) {
            for (TutorCourseAssociation e : tutorCourseList) {
                count += e.getCourseCode().equals(courseCode) ? 1 : 0;
            }
        }
        Set<String> elsewhere = groupsElsewhere(faculty, courseCode);
        for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
            count += e.getCourseCode().equals(courseCode) && !elsewhere.contains(e.getGroupId()) ? 1 : 0;
        }
        return count;
    }

    /** Removes what countAssignments counts. */
    public void removeAssignments(Faculty faculty, String courseCode) {
        if (!isCourseElsewhere(faculty, courseCode)) {
            for (TutorCourseAssociation e : tutorCourseList) {
                if (e.getCourseCode().equals(courseCode)) {
                    tutorCourseList.remove(tutorCourseList.positionOf(e));
                }
            }
        }
        Set<String> elsewhere = groupsElsewhere(faculty, courseCode);
        for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
            if (e.getCourseCode().equals(courseCode) && !elsewhere.contains(e.getGroupId())) {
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

    /**
     * Gives a course of this faculty another code. When another faculty has the old code too, only what is
     * of this faculty's programmes changes. The tutors stay with the other course then, and those of this
     * faculty's groups get the new one as well. Returns how many tutors stay.
     */
    public int renameCourse(Faculty faculty, String oldCode, String newCode) {
        if (oldCode.equals(newCode)) {
            return 0;
        }
        Set<String> programmes = programmesElsewhere(faculty, oldCode);
        Set<String> studentsElsewhere = new HashSet<>();
        for (Student student : DoublyLinkedList.combine(
                DoublyLinkedList.combine(studentList, blackList), removedList)) {
            if (programmes.contains(student.getChosenProgramme())) {
                studentsElsewhere.add(student.getStudentId());
            }
        }
        renameCourse(studentCourseList, studentsElsewhere, oldCode, newCode);
        renameCourse(studentCourseHistory, studentsElsewhere, oldCode, newCode);

        Set<String> groupsElsewhere = groupsElsewhere(faculty, oldCode);
        Set<String> groupTutors = new HashSet<>();
        for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
            if (e.getCourseCode().equals(oldCode) && !groupsElsewhere.contains(e.getGroupId())) {
                e.setCourseCode(newCode);
                groupTutors.add(e.getTutorid());
            }
        }

        boolean isElsewhere = isCourseElsewhere(faculty, oldCode);
        Set<String> staying = new HashSet<>();
        DoublyLinkedList<TutorCourseAssociation> added = new DoublyLinkedList<>();
        for (TutorCourseAssociation e : tutorCourseList) {
            if (!e.getCourseCode().equals(oldCode)) {
                continue;
            }
            if (!isElsewhere) {
                e.setCourseCode(newCode);
                continue;
            }
            staying.add(e.getTutorId());
            if (groupTutors.contains(e.getTutorId())) {
                added.add(new TutorCourseAssociation(e.getTutorId(), newCode, e.getTutorType()));
            }
        }
        for (TutorCourseAssociation e : added) {
            tutorCourseList.add(e);
        }
        return staying.size();
    }

    private static void renameCourse(DoublyLinkedList<StudentCourseAssociation> enrolments,
            Set<String> studentsElsewhere, String oldCode, String newCode) {
        for (StudentCourseAssociation e : enrolments) {
            if (e.getCourseCode().equals(oldCode) && !studentsElsewhere.contains(e.getStudentId())) {
                e.setCourseCode(newCode);
            }
        }
    }
}
