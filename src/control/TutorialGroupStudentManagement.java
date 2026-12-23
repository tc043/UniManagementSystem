package control;

import adt.DoublyLinkedList;
import adt.LinkedQueue;
import boundary.TutorialGroupStudentManagementUI;
import entity.Programme;
import entity.Student;
import entity.TutorialGroup;
import java.util.HashSet;
import java.util.Set;
import utility.UI;

public class TutorialGroupStudentManagement {

    private static final TutorialGroupStudentManagementUI ui = new TutorialGroupStudentManagementUI();
    private final DoublyLinkedList<Student> studentList;
    private final DoublyLinkedList<Programme> programmeList;
    private final DoublyLinkedList<Student> waitingListHistory;

    public TutorialGroupStudentManagement(DoublyLinkedList<Student> studentList,
            DoublyLinkedList<Programme> programmeList,
            DoublyLinkedList<Student> waitingListHistory) {
        this.studentList = studentList;
        this.programmeList = programmeList;
        this.waitingListHistory = waitingListHistory;
    }

    public void run() {
        boolean exit = false;
        while (!exit) {
            switch (ui.tutorialGroupStudentManagementMenu()) {
                case 1 -> addStudentToTutorialGroup();
                case 2 -> removeStudentFromTutorialGroup();
                case 3 -> changeTutorialGroupForStudent();
                case 4 -> listAllStudentsInTutorialGroup();
                case 5 -> searchStudentInTutorialGroup();
                case 6 -> manageWaitingList();
                case 7 -> exit = true;
            }
        }
        UI.exit();
    }

    /** Asks for a programme. Says so and returns null when there is none with that ID. */
    private Programme askProgramme() {
        Programme programme = ui.getProgramme(programmeList);
        if (programme == null) {
            UI.message("Programme not found.");
        }
        return programme;
    }

    /** Asks for a group of the programme. Says so and returns null when there is none with that ID. */
    private TutorialGroup askGroup(Programme programme) {
        TutorialGroup group = ui.getTutorialGroup(programme.getProgrammeId(), programme.getTutorialGroupList());
        if (group == null) {
            UI.message("Tutorial Group not found.");
        }
        return group;
    }

    /** Asks for a student of the group. Says so and returns null when there is none with that ID. */
    private Student askStudent(TutorialGroup group) {
        Student student = ui.getStudent(group.getEnrolledStudents());
        if (student == null) {
            UI.message("Student not found.");
        }
        return student;
    }

    private static boolean isFull(TutorialGroup group) {
        return group.getEnrolledStudents().size() >= group.getCapacity();
    }

    private void addStudentToTutorialGroup() {
        UI.nextSlide();
        UI.title("Add Student To Tutorial Group");
        Programme programme = askProgramme();
        if (programme == null) {
            return;
        }
        TutorialGroup group = askGroup(programme);
        if (group == null) {
            return;
        }

        do {
            if (programme.getWaitingListQueue().isEmpty()) {
                UI.message("Waiting list queue is empty.");
                return;
            }
            if (isFull(group)) {
                UI.message("Out of capacity. ");
                return;
            }
            addFirstInQueue(programme, group);
        } while (ui.nextStudent());
    }

    private void addFirstInQueue(Programme programme, TutorialGroup group) {
        Student student = programme.getWaitingListQueue().peek();
        if (!UI.confirmUI(student.details() + student.getName()
                + " will be added to tutorial group " + group.getGroupId())) {
            UI.message("Adding student to tutorial group is cancelled.");
            return;
        }
        programme.getWaitingListQueue().dequeue();
        group.getEnrolledStudents().add(student);
        System.out.println("Student added successfully to tutorial group " + group.getGroupId()
                + " Of Programme " + programme.getProgrammeId());
    }

    private void removeStudentFromTutorialGroup() {
        UI.nextSlide();
        UI.title("Remove Student From Tutorial Group");
        Programme programme = askProgramme();
        if (programme == null) {
            return;
        }
        TutorialGroup group = askGroup(programme);
        if (group == null) {
            return;
        }
        ui.showStudentList(group.getEnrolledStudents());
        Student student = askStudent(group);
        if (student == null) {
            return;
        }

        if (!UI.confirmUI(student.details() + student.getName()
                + " will be removed from tutorial group " + group.getGroupId())) {
            UI.message("Removing Student from tutorial group is cancelled.");
            return;
        }
        takeOut(student, group);
        // The student can be queued again.
        waitingListHistory.remove(waitingListHistory.positionOf(student));
        System.out.println("Student is removed successfully from tutorial group " + group.getGroupId()
                + " Of Programme " + programme.getProgrammeId());
    }

    /** Takes the student out of the group, also as its representative. */
    private static void takeOut(Student student, TutorialGroup group) {
        DoublyLinkedList<Student> students = group.getEnrolledStudents();
        students.remove(students.positionOf(student));
        if (student.equals(group.getGroupRep())) {
            group.setGroupRep(null);
        }
    }

    private void changeTutorialGroupForStudent() {
        UI.nextSlide();
        UI.title("Change Tutorial Group For Student");
        Programme programme = askProgramme();
        if (programme == null) {
            return;
        }
        TutorialGroup oldGroup = askGroup(programme);
        if (oldGroup == null) {
            return;
        }
        Student student = askStudent(oldGroup);
        if (student == null) {
            return;
        }
        System.out.println("Change to : ");
        TutorialGroup newGroup = askGroup(programme);
        if (newGroup == null) {
            return;
        }
        if (newGroup == oldGroup) {
            UI.message("Student is already in tutorial group " + oldGroup.getGroupId() + ".");
            return;
        }
        if (isFull(newGroup)) {
            UI.message("Out of capacity. ");
            return;
        }

        if (!UI.confirmUI(student.details() + student.getName() + " will be changed from tutorial group "
                + oldGroup.getGroupId() + " to " + newGroup.getGroupId())) {
            UI.message("Changing tutorial groups for student is cancelled.");
            return;
        }
        newGroup.getEnrolledStudents().add(student);
        takeOut(student, oldGroup);
        System.out.println("Student is changed successfully to tutorial group " + newGroup.getGroupId()
                + " Of Programme " + programme.getProgrammeId());
    }

    private void listAllStudentsInTutorialGroup() {
        UI.nextSlide();
        UI.title("List All Students");
        Programme programme = askProgramme();
        if (programme == null) {
            return;
        }
        TutorialGroup group = askGroup(programme);
        if (group == null) {
            return;
        }
        if (group.getEnrolledStudents().isEmpty()) {
            UI.message("Student not found.");
            return;
        }
        ui.showStudentList(group.getEnrolledStudents());
        UI.pressToCont();
    }

    private void searchStudentInTutorialGroup() {
        UI.nextSlide();
        UI.title("Search Student");
        Programme programme = askProgramme();
        if (programme == null) {
            return;
        }
        TutorialGroup group = askGroup(programme);
        if (group == null) {
            return;
        }
        Student student = askStudent(group);
        if (student == null) {
            return;
        }
        System.out.println(student.details());
        UI.pressToCont();
    }

    private void manageWaitingList() {
        UI.nextSlide();
        boolean exit = false;
        while (!exit) {
            switch (ui.waitingListMenu()) {
                case 1 -> addStudentsToQueue();
                case 2 -> showQueueLength();
                case 3 -> exit = true;
            }
        }
    }

    private void addStudentsToQueue() {
        UI.nextSlide();
        UI.title("Add Students To Waiting List Queue");
        Programme programme = askProgramme();
        if (programme == null) {
            return;
        }
        if (studentList.isEmpty()) {
            UI.message("Students not found.");
            return;
        }

        boolean added = false;
        Set<Student> waited = new HashSet<>();
        waitingListHistory.forEach(waited::add);
        for (Student student : studentList) {
            if (!student.getChosenProgramme().equals(programme.getProgrammeId()) || waited.contains(student)) {
                continue;
            }
            if (!UI.confirmUI(student.details() + student.getName() + " will be added to waiting list queue.")) {
                UI.message("Action cancelled.");
                continue;
            }
            programme.getWaitingListQueue().enqueue(student);
            waitingListHistory.add(student);
            waited.add(student);
            added = true;
            System.out.println("Student added to waiting list.");
            if (!ui.nextStudent()) {
                break;
            }
        }
        if (!added) {
            UI.message("Student Not found.");
        }
    }

    private void showQueueLength() {
        UI.nextSlide();
        UI.title("View Waiting List Queue");
        Programme programme = askProgramme();
        if (programme == null) {
            return;
        }
        LinkedQueue<Student> queue = programme.getWaitingListQueue();
        if (queue.isEmpty()) {
            UI.message(" No Students are in the queue.");
        } else {
            System.out.println("Waiting list queue: " + queue.size());
        }
    }
}
