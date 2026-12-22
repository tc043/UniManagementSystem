package control;

import adt.DoublyLinkedList;
import adt.LinkedQueue;
import entity.Registrant;
import entity.Student;
import entity.StudentCourseAssociation;
import entity.TutorCourseAssociation;
import entity.TutorialGroup;
import entity.TutorialGrpCourseAssociation;

/**
 * Everything outside the faculties that stores a programme ID or a course code.
 * When one is renamed, the records here must follow.
 */
public class CodeReferences {

    private final LinkedQueue<Registrant> registrantQueue;
    private final DoublyLinkedList<Registrant> rejectedList;
    private final DoublyLinkedList<Student> studentList;
    private final DoublyLinkedList<Student> blackList;
    private final DoublyLinkedList<Student> removedList;
    private final DoublyLinkedList<TutorialGroup> tutorialGroupList;
    private final DoublyLinkedList<StudentCourseAssociation> studentCourseList;
    private final DoublyLinkedList<TutorCourseAssociation> tutorCourseList;
    private final DoublyLinkedList<TutorialGrpCourseAssociation> tutorialGrpCourseList;

    public CodeReferences(LinkedQueue<Registrant> registrantQueue,
            DoublyLinkedList<Registrant> rejectedList,
            DoublyLinkedList<Student> studentList,
            DoublyLinkedList<Student> blackList,
            DoublyLinkedList<Student> removedList,
            DoublyLinkedList<TutorialGroup> tutorialGroupList,
            DoublyLinkedList<StudentCourseAssociation> studentCourseList,
            DoublyLinkedList<TutorCourseAssociation> tutorCourseList,
            DoublyLinkedList<TutorialGrpCourseAssociation> tutorialGrpCourseList) {
        this.registrantQueue = registrantQueue;
        this.rejectedList = rejectedList;
        this.studentList = studentList;
        this.blackList = blackList;
        this.removedList = removedList;
        this.tutorialGroupList = tutorialGroupList;
        this.studentCourseList = studentCourseList;
        this.tutorCourseList = tutorCourseList;
        this.tutorialGrpCourseList = tutorialGrpCourseList;
    }

    public void renameProgramme(String oldId, String newId) {
        // The queue has no iterator: take each registrant out and put it back.
        for (int i = registrantQueue.size(); i > 0; i--) {
            Registrant registrant = registrantQueue.dequeue();
            renameProgramme(registrant, oldId, newId);
            registrantQueue.enqueue(registrant);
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

    public void renameCourse(String oldCode, String newCode) {
        for (StudentCourseAssociation e : studentCourseList) {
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
